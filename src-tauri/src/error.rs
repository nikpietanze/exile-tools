use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error, Serialize, Deserialize)]
pub enum ExileError {
    #[error("Configuration error: {0}")]
    Config(String),

    #[error("IO error: {0}")]
    Io(String),

    #[error("JSON error: {0}")]
    Json(String),

    #[error("Network error: {0}")]
    Network(String),

    #[error("System error: {0}")]
    System(String),

    #[error("Parse error: {0}")]
    Parse(String),
}

impl From<std::io::Error> for ExileError {
    fn from(err: std::io::Error) -> Self {
        ExileError::Io(err.to_string())
    }
}

impl From<serde_json::Error> for ExileError {
    fn from(err: serde_json::Error) -> Self {
        ExileError::Json(err.to_string())
    }
}

impl From<reqwest::Error> for ExileError {
    fn from(err: reqwest::Error) -> Self {
        ExileError::Network(err.to_string())
    }
}

pub type Result<T> = std::result::Result<T, ExileError>;