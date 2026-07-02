use thiserror::Error;

#[derive(Error, Debug)]
pub enum GeminiApiError {
    #[error("HTTP Request Failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Network Error: {0}")]
    Network(String),
    #[error("Authentication Error: {0}")]
    Auth(String),
    #[error("Parse Error: {0}")]
    Parse(String),
    #[error("Session Expired: {0}")]
    SessionExpired(String),
    #[error("User Cancelled")]
    Cancelled,
    #[error("Other Error: {0}")]
    Other(String),
}

impl From<String> for GeminiApiError {
    fn from(s: String) -> Self {
        GeminiApiError::Other(s)
    }
}
