use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error, Serialize, Deserialize)]
pub enum ExileError {
    #[error("Configuration error: {0}")]
    Config(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("System error: {0}")]
    System(String),

    #[error("Parse error: {0}")]
    Parse(String),
}

impl From<ExileError> for tauri::InvokeError {
    fn from(err: ExileError) -> Self {
        tauri::InvokeError::from(err.to_string())
    }
}

pub type Result<T> = std::result::Result<T, ExileError>;