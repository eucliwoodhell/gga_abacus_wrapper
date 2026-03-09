use serde::{Deserialize, Serialize};

#[derive(Serialize, Debug, Clone)]
pub struct ChatCompletionsRequest {
    pub model: String,
    pub messages: Vec<Message>,
    pub temperature: f32,
}

#[derive(Serialize, Debug, Clone)]
pub struct Message {
    pub role: String,
    pub content: String,
}

#[derive(Deserialize, Debug)]
pub struct ChatCompletionsResponse {
    pub choices: Vec<Choice>,
}

#[derive(Deserialize, Debug)]
pub struct Choice {
    pub message: ChoiceMessage,
}

#[derive(Deserialize, Debug)]
pub struct ChoiceMessage {
    pub content: String,
}

pub fn build_request(prompt: &str, model: &str) -> ChatCompletionsRequest {
    ChatCompletionsRequest {
        model: model.to_string(),
        messages: vec![
            Message {
                role: "system".to_string(),
                content: "You are a strict code reviewer. Follow the provided rules file. Output must include STATUS: PASSED or STATUS: FAILED and follow the required response format.".to_string(),
            },
            Message {
                role: "user".to_string(),
                content: prompt.to_string(),
            },
        ],
        temperature: 0.0,
    }
}

pub fn extract_content(json_body: &str) -> Result<String, String> {
    let parsed: ChatCompletionsResponse =
        serde_json::from_str(json_body).map_err(|e| format!("invalid json: {e}"))?;

    let content = parsed
        .choices
        .first()
        .map(|c| c.message.content.trim().to_string())
        .ok_or_else(|| "empty choices".to_string())?;

    Ok(content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_request_contains_system_and_user_messages() {
        let req = build_request("PROMPT_X", "route-llm");
        assert_eq!(req.model, "route-llm");
        assert_eq!(req.temperature, 0.0);
        assert_eq!(req.messages.len(), 2);
        assert_eq!(req.messages[0].role, "system");
        assert!(req.messages[0].content.contains("strict code reviewer"));
        assert_eq!(req.messages[1].role, "user");
        assert_eq!(req.messages[1].content, "PROMPT_X");
    }

    #[test]
    fn extract_content_ok() {
        let body = r#"
        {
          "choices": [
            { "message": { "content": "STATUS: PASSED\nAll good." } }
          ]
        }"#;

        let out = extract_content(body).unwrap();
        assert!(out.starts_with("STATUS: PASSED"));
    }

    #[test]
    fn extract_content_empty_choices_fails() {
        let body = r#"{ "choices": [] }"#;
        let err = extract_content(body).unwrap_err();
        assert!(err.contains("empty choices"));
    }

    #[test]
    fn extract_content_invalid_json_fails() {
        let body = "not json";
        let err = extract_content(body).unwrap_err();
        assert!(err.contains("invalid json"));
    }
}
