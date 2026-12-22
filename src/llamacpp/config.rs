use std::time::Duration;

/// Default maximum duration for an HTTP request.
pub const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_secs(120);

/// Configuration for connection to a llama.cpp server.
#[derive(Debug, Clone)]
pub struct LlamaCppConfig {
    /// Base URL, including the API prefix.
    ///
    /// Example: http://127.0.0.1:8080/v1
    pub base_url: String,

    /// Default model identifier.
    pub model: String,

    /// Maximum duration for an HTTP request.
    pub request_timeout: Duration,
}

impl LlamaCppConfig {
    pub fn new(base_url: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            model: model.into(),
            request_timeout: DEFAULT_REQUEST_TIMEOUT,
        }
    }

    pub fn with_request_timeout(mut self, timeout: Duration) -> Self {
        self.request_timeout = timeout;
        self
    }
}
