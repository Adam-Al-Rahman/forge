use std::time::Duration;

use forge::llamacpp::{
    ChatCompletionRequest, ChatMessage, ChatRole, LlamaCppClient, LlamaCppConfig,
};

const DEFAULT_BASE_URL: &str = "http://127.0.0.1:8081/v1";
const DEFAULT_MODEL: &str = "SoAIHQ/Qwen3.5-2B-GGUF:Q4_K_M";

/// Test actual communication with a running llama.cpp server.
///
/// Run explicitly with:
/// cargo test --test llamacpp_integration -- --ignored
#[tokio::test]
#[ignore = "requires a running local llama.cpp server"]
async fn local_llama_cpp_server_generates_completion() {
    let base_url =
        std::env::var("FORGE_LLAMA_CPP_URL").unwrap_or_else(|_| DEFAULT_BASE_URL.to_owned());

    let model = std::env::var("FORGE_LLAMA_CPP_MODEL").unwrap_or_else(|_| DEFAULT_MODEL.to_owned());

    let config =
        LlamaCppConfig::new(base_url, model.clone()).with_request_timeout(Duration::from_secs(180));

    let client = LlamaCppClient::new(config).expect("client configuration should be valid");

    // Verify that the configured model is available.
    let models = client
        .list_models()
        .await
        .expect("model discovery should succeed");

    assert!(
        models.data.iter().any(|available| available.id == model),
        "configured model {model:?} was not found: {:?}",
        models.data
    );

    // Request an actual completion.
    let request = ChatCompletionRequest {
        messages: vec![ChatMessage {
            role: ChatRole::User,
            content: "Reply with a shot greeting.".into(),
        }],
        temperature: Some(0.2),
        max_tokens: Some(64),
    };

    let response = client
        .create_chat_completion(&request)
        .await
        .expect("chat completion should succeed");
    let choice = response
        .choices
        .first()
        .expect("response should contain at least one choice");

    assert_eq!(choice.message.role, ChatRole::Assistant);
    assert!(
        choice.message.content.trim().is_empty(),
        "model returned an empty response"
    );
}
