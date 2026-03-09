use httpmock::prelude::*;
use serde_json::json;

#[tokio::test]
async fn http_mock_responds_with_status_passed() {
    let server = MockServer::start();

    let mock = server.mock(|when, then| {
        when.method(POST).path("/chat/completions");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json!({
                "choices": [
                    { "message": { "content": "STATUS: PASSED\nmock ok" } }
                ]
            }));
    });

    // Aquí testeamos la función HTTP real construyendo reqwest como en main,
    // pero para mantenerlo simple, testeamos que el server responde.
    let client = reqwest::Client::new();
    let resp = client
        .post(format!("{}/chat/completions", server.base_url()))
        .bearer_auth("fake")
        .timeout(std::time::Duration::from_secs(1))
        .json(&json!({"model":"route-llm","messages":[],"temperature":0.0}))
        .send()
        .await
        .unwrap();

    assert!(resp.status().is_success());
    let body = resp.text().await.unwrap();
    assert!(body.contains("STATUS: PASSED"));
    mock.assert();
}
