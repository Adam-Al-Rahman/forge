use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ModelList {
    pub data: Vec<Model>,
    pub object: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Model {
    pub id: String,
    pub object: Option<String>,
    pub created: Option<u64>,
    pub owned_by: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChatRole {
    System,
    User,
    Assistant,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub content: String,
}

/// Application-level request.
///
/// The model is supplied by LlamaCppConfig.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatCompletionRequest {
    pub messages: Vec<ChatMessage>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ChatCompletionResponse {
    pub id: String,
    pub object: Option<String>,
    pub created: Option<u64>,
    pub model: String,
    pub choices: Vec<ChatCompletionChoice>,
    pub usage: Option<CompletionUsage>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ChatCompletionChoice {
    pub index: u32,
    pub message: ChatMessage,
    pub fnish_reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CompletionUsage {
    pub prompt_tokens: Option<u64>,
    pub completion_tokens: Option<u64>,
    pub total_tokens: Option<u64>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn model_list_deserializes_llama_cpp_response() {
        let response = json!({
            "object": "list",
            "data": [{
                "id": "Qwen3.5-2B",
                "object": "model",
                "created": 1797836031,
                "owned_by": "llamacpp"
            }],
            "models": [{
                "name": "Qwen3.5-2B",
                "capabilities": ["completion"]
            }]
        });

        let models: ModelList = serde_json::from_value(response).unwrap();

        assert_eq!(models.data.len(), 1);
        assert_eq!(models.data[0].id, "Qwen3.5-2B");
        assert_eq!(models.data[0].owned_by.as_deref(), Some("llamacpp"));
    }

    #[test]
    fn chat_request_serializes_openai_message_format() {
        let request = ChatCompletionRequest {
            messages: vec![ChatMessage {
                role: ChatRole::User,
                content: "Explain Rust ownership.".into(),
            }],
            temperature: Some(0.2),
            max_tokens: Some(256),
        };

        let actual = serde_json::to_value(request).unwrap();

        let expected = json!({
            "messages": [{
                "role": "user",
                "content": "Explain Rust ownership."
            }],
            "temperature": 0.2,
            "max_tokens": 256
        });

        assert_eq!(actual["messages"], expected["messages"]);
        assert_eq!(actual["max_tokens"], expected["max_tokens"]);

        let actual_temperature = actual["temperature"]
            .as_f64()
            .expect("temperature should be a JSON number");

        assert!(
            (actual_temperature - 0.2).abs() < f32::EPSILON as f64,
            "expected temperature approximately 0.2, got {actual_temperature}"
        );
    }

    #[test]
    fn optional_request_parameters_are_omitted() {
        let request = ChatCompletionRequest {
            messages: vec![ChatMessage {
                role: ChatRole::User,
                content: "Hello".into(),
            }],
            temperature: None,
            max_tokens: None,
        };

        let actual = serde_json::to_value(request).unwrap();

        assert!(actual.get("temperature").is_none());
        assert!(actual.get("max_tokens").is_none());
    }

    #[test]
    fn chat_response_deserializes_openai_format() {
        let response = json!({
            "id": "chatcmpl-test",
            "object": "chat.completion",
            "created": 1797836031,
            "model": "Qwen3.5-2B",
            "choices": [{
                "index": 0,
                "message": {
                    "role": "assistant",
                    "content": "Rust uses ownership."
                },
                "finish_reason": "stop"
            }],
            "usage": {
                "prompt_tokens": 12,
                "completion_tokens": 8,
                "total_tokens": 20
            }
        });

        let completion: ChatCompletionResponse = serde_json::from_value(response).unwrap();

        assert_eq!(completion.id, "chatcmpl-test");
        assert_eq!(completion.choices.len(), 1);

        assert_eq!(
            completion.choices[0].message.content,
            "Rust uses ownership."
        );

        assert_eq!(completion.usage.unwrap().total_tokens, Some(20));
    }
}
