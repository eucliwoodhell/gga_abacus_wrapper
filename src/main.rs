use std::env;
use std::io::{self, Read};
use std::time::Duration;

use gga_abacus_wrapper::{build_request, extract_content};

#[tokio::main]
async fn main() {
    let mut prompt = String::new();
    if let Err(e) = io::stdin().read_to_string(&mut prompt) {
        eprintln!("STATUS: FAILED");
        eprintln!("provider:error - failed to read stdin - {e} - check piping from gga");
        std::process::exit(1);
    }

    let api_key = match env::var("ABACUS_API_KEY") {
        Ok(v) if !v.trim().is_empty() => v,
        _ => {
            eprintln!("STATUS: FAILED");
            eprintln!("provider:error - missing ABACUS_API_KEY - set ABACUS_API_KEY - cannot call RouteLLM");
            std::process::exit(1);
        }
    };

    let base_url =
        env::var("ABACUS_BASE_URL").unwrap_or_else(|_| "https://routellm.abacus.ai/v1".to_string());
    let model = env::var("ABACUS_MODEL").unwrap_or_else(|_| "route-llm".to_string());
    let timeout_secs: u64 = env::var("ABACUS_TIMEOUT_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(300);

    let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));
    let body = build_request(&prompt, &model);

    if base_url.starts_with("http://") {
        eprintln!("STATUS: FAILED");
        eprintln!("provider:error - insecure base url - {base_url} - check ABACUS_BASE_URL");
        std::process::exit(1);
    }

    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            eprintln!("STATUS: FAILED");
            eprintln!("provider:error - failed to build http client - {e} - reqwest config issue");
            std::process::exit(1);
        }
    };

    let resp = match client
        .post(url)
        .bearer_auth(api_key)
        .json(&body)
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("STATUS: FAILED");
            eprintln!("provider:error - request failed - {e} - check network/ABACUS_API_KEY");
            std::process::exit(1);
        }
    };

    let status = resp.status();
    let text = match resp.text().await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("STATUS: FAILED");
            eprintln!("provider:error - failed reading response body - {e} - unexpected response");
            std::process::exit(1);
        }
    };

    if !status.is_success() {
        eprintln!("STATUS: FAILED");
        eprintln!(
            "provider:error - http {} - {} - check auth/model/base_url",
            status.as_u16(),
            text
        );
        std::process::exit(1);
    }

    match extract_content(&text) {
        Ok(content) => println!("{content}"),
        Err(e) => {
            eprintln!("STATUS: FAILED");
            eprintln!("provider:error - {e} - response json did not match expected schema");
            std::process::exit(1);
        }
    }
}
