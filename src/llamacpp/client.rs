use reqwest::{Client, Response, Url};
use serde::{Serialize, de::DeserializeOwned};

use super::{
    ChatCompletionRequest, ChatCompletionResponse, LlamaCppConfig, LlamaCppError, ModelList,
};

/// Client for communicating with a local llama.cpp server.
#[derive(Debug, Clone)]
pub struct LlamaCppClient {
    http: Client,
    models_url: Url,
    chat_completions_url: Url,
    model: String,
}

/// Deserialize a successful HTTP response as JSON.
///
/// Separates JSON deserialization errors from HTTP transport errors.
async fn decode_json<T>(response: Response) -> Result<T, LlamaCppError>
where
    T: DeserializeOwned,
{
    let body = response
        .bytes()
        .await
        .map_err(LlamaCppError::from_response_body)?;

    serde_json::from_slice(&body).map_err(LlamaCppError::InvalidResponse)
}

impl LlamaCppClient {
    /// Create a llama.cpp client from configuration.
    pub fn new(config: LlamaCppConfig) -> Result<Self, LlamaCppError> {
        if config.request_timeout.is_zero() {
            return Err(LlamaCppError::InvalidTimeout);
        }

        let mut base_url = Url::parse(&config.base_url)
            .map_err(|_| LlamaCppError::InvalidBaseUrl(config.base_url.clone()))?;

        if !matches!(base_url.scheme(), "http" | "https")
            || base_url.query().is_some()
            || base_url.fragment().is_some()
        {
            return Err(LlamaCppError::InvalidBaseUrl(config.base_url.clone()));
        }

        // Preserve an existing API prefix such as /v1.
        let path = base_url.path().trim_end_matches('/');
        base_url.set_path(&format!("{path}/"));

        let models_url = base_url
            .join("models")
            .map_err(|_| LlamaCppError::InvalidBaseUrl(config.base_url.clone()))?;

        let chat_completions_url = base_url
            .join("chat/completions")
            .map_err(|_| LlamaCppError::InvalidBaseUrl(config.base_url.clone()))?;

        let http = Client::builder().timeout(config.request_timeout).build()?;

        Ok(Self {
            http,
            models_url,
            chat_completions_url,
            model: config.model,
        })
    }

    /// Retrieve the models available on the server.
    pub async fn list_models(&self) -> Result<ModelList, LlamaCppError> {
        let response = self.http.get(self.models_url.clone()).send().await?;

        let response = ensure_success(response).await?;

        decode_json(response).await
    }

    /// Generate a synchronous chat completion.
    pub async fn create_chat_completion(
        &self,
        request: &ChatCompletionRequest,
    ) -> Result<ChatCompletionResponse, LlamaCppError> {
        let payload = ChatCompletionPayload {
            model: &self.model,
            request,
        };

        let response = self
            .http
            .post(self.chat_completions_url.clone())
            .json(&payload)
            .send()
            .await?;

        let response = ensure_success(response).await?;

        decode_json(response).await
    }
}

/// OpenAI-compatible request payload with the configured model.
#[derive(Serialize)]
struct ChatCompletionPayload<'a> {
    model: &'a str,

    #[serde(flatten)]
    request: &'a ChatCompletionRequest,
}

/// Convert non-success HTTP responses into API errors.
async fn ensure_success(response: Response) -> Result<Response, LlamaCppError> {
    if response.status().is_success() {
        return Ok(response);
    }

    let status = response.status().as_u16();

    let body = response
        .bytes()
        .await
        .map_err(LlamaCppError::from_response_body)?;

    let body = String::from_utf8_lossy(&body).into_owned();

    Err(LlamaCppError::Api { status, body })
}

#[cfg(test)]
mod tests {
    use std::{net::TcpListener, time::Duration};

    use serde_json::json;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{body_json, method, path},
    };

    use super::{
        super::{ChatMessage, ChatRole},
        *,
    };

    fn test_config(server: &MockServer) -> LlamaCppConfig {
        LlamaCppConfig::new(format!("{}/v1", server.uri()), "test-model")
    }

    fn chat_request() -> ChatCompletionRequest {
        ChatCompletionRequest {
            messages: vec![ChatMessage {
                role: ChatRole::User,
                content: "Hello".into(),
            }],
            temperature: None,
            max_tokens: Some(64),
        }
    }

    #[tokio::test]
    async fn list_models_sends_get_and_deserializes_response() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/v1/models"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "object": "list",
                "data": [{
                    "id": "test-model",
                    "object": "model",
                    "owned_by": "llamacpp"
                }]
            })))
            .expect(1)
            .mount(&server)
            .await;

        let client = LlamaCppClient::new(test_config(&server)).unwrap();

        let models = client.list_models().await.unwrap();

        assert_eq!(models.data.len(), 1);
        assert_eq!(models.data[0].id, "test-model");
        assert_eq!(models.data[0].owned_by.as_deref(), Some("llamacpp"));
    }

    #[tokio::test]
    async fn chat_completion_sends_correct_request() {
        let server = MockServer::start().await;

        Mock::given(method("POST"))
            .and(path("/v1/chat/completions"))
            .and(body_json(json!({
                "model": "test-model",
                "messages": [{
                    "role": "user",
                    "content": "Hello"
                }],
                "max_tokens": 64
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "id": "chatcmpl-test",
                "object": "chat.completion",
                "model": "test-model",
                "choices": [{
                    "index": 0,
                    "message": {
                        "role": "assistant",
                        "content": "Hello from the model"
                    },
                    "finish_reason": "stop"
                }]
            })))
            .expect(1)
            .mount(&server)
            .await;

        let client = LlamaCppClient::new(test_config(&server)).unwrap();

        let response = client
            .create_chat_completion(&chat_request())
            .await
            .unwrap();

        assert_eq!(response.model, "test-model");
        assert_eq!(response.choices[0].message.content, "Hello from the model");
    }

    #[tokio::test]
    async fn http_error_returns_api_error() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/v1/models"))
            .respond_with(ResponseTemplate::new(500).set_body_string("internal server error"))
            .mount(&server)
            .await;

        let client = LlamaCppClient::new(test_config(&server)).unwrap();

        match client.list_models().await {
            Err(LlamaCppError::Api { status, body }) => {
                assert_eq!(status, 500);
                assert!(body.contains("internal server error"));
            }
            other => panic!("expected API error, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn invalid_json_returns_invalid_response() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/v1/models"))
            .respond_with(ResponseTemplate::new(200).set_body_string("{ invalid json"))
            .mount(&server)
            .await;

        let client = LlamaCppClient::new(test_config(&server)).unwrap();

        let result = client.list_models().await;

        assert!(matches!(result, Err(LlamaCppError::InvalidResponse(_))));
    }

    #[tokio::test]
    async fn request_timeout_is_reported() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/v1/models"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_delay(Duration::from_millis(200))
                    .set_body_json(json!({
                        "object": "list",
                        "data": []
                    })),
            )
            .mount(&server)
            .await;

        let config = test_config(&server).with_request_timeout(Duration::from_millis(20));

        let client = LlamaCppClient::new(config).unwrap();

        let result = client.list_models().await;

        assert!(matches!(result, Err(LlamaCppError::Timeout(_))));
    }

    #[tokio::test]
    async fn connection_failure_is_reported() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();

        let address = listener.local_addr().unwrap();

        drop(listener);

        let config = LlamaCppConfig::new(format!("http://{address}/v1"), "test-model");

        let client = LlamaCppClient::new(config).unwrap();

        let result = client.list_models().await;

        assert!(matches!(result, Err(LlamaCppError::Connection(_))));
    }

    #[test]
    fn zero_timeout_is_rejected() {
        let config = LlamaCppConfig::new("http://127.0.0.1:8081/v1", "test-model")
            .with_request_timeout(Duration::ZERO);

        let result = LlamaCppClient::new(config);

        assert!(matches!(result, Err(LlamaCppError::InvalidTimeout)));
    }
}
