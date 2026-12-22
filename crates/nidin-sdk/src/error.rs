use thiserror::Error;

pub type Result<T> = std::result::Result<T, NidinError>;

#[derive(Debug, Error)]
pub enum NidinError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("HTTP error status {status}: {body}")]
    HttpStatus { status: u16, body: String },

    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Nidin API error (status {status}): {message}")]
    Api {
        status: i64,
        message: String,
        description: String,
    },

    #[error("Authentication required: please call login_web or set_session first")]
    Unauthenticated,

    #[error("Invalid menu payload: {0}")]
    InvalidMenu(String),

    #[error("Invalid LINE Pay confirm URL: {0}")]
    InvalidConfirmUrl(String),
}
