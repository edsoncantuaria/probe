//! Errors returned by the core. Messages are stable keys-in-spirit: the UI maps variants to translated text.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("invalid cURL command: {0}")]
    Curl(String),
    #[error("invalid collection document: {0}")]
    Document(String),
    #[error("unsupported format: {0}")]
    Unsupported(String),
    #[error("secret vault unavailable: {0}")]
    Vault(String),
    #[error("variable `{0}` is not defined")]
    UndefinedVariable(String),
    #[error("transport error: {0}")]
    Transport(String),
    #[error("invalid URL: {0}")]
    Url(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, Error>;
