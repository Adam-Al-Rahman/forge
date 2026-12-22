use thiserror::Error;

#[derive(Debug, Error)]
pub enum LlamaCppError {
    #[error("invalid llama.cpp base URL: {0}")]
    InvalidBaseUrl(String),

    #[error("request timed out")]
    Timeout(#[source] reqwest::Error),

    #[error("could not connect to llama.cpp")]
    Connection(#[source] reqwest::Error),

    #[error("HTTP transport failed: {0}")]
    Transport(#[source] reqwest::Error),

    #[error("llama.cpp returned HTTP {status}: {body}")]
    Api { status: u16, body: String },

    #[error("llama.cpp returned an invalid JSON response: {0}")]
    InvalidResponse(#[source] serde_json::Error),

    #[error("could not read llama.cpp response body: {0}")]
    ResponseBody(#[source] reqwest::Error),

    #[error("request timeout must be greater than zero")]
    InvalidTimeout,
}

impl From<reqwest::Error> for LlamaCppError {
    fn from(error: reqwest::Error) -> Self {
        if error.is_timeout() {
            Self::Timeout(error)
        } else if error.is_connect() {
            Self::Connection(error)
        } else {
            Self::Transport(error)
        }
    }
}

impl LlamaCppError {
    /// Classify failures encountered while reading an HTTP response body.
    pub(crate) fn from_response_body(error: reqwest::Error) -> Self {
        if error.is_timeout() {
            Self::Timeout(error)
        } else {
            Self::ResponseBody(error)
        }
    }
}
