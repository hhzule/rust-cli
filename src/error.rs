
use thiserror::Error;


#[derive(Error, Debug)]
pub enum TodoError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::error::Error),

    #[error("Todo not found: {0}")]
    NotFound(String),

    #[error("Invalid todo ID: {0}")]
    InvalidId(String),

    #[error("Storage path not set")]
    NoStoragePath,

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("Serialization error: {0}")]
    Serialization(String),
}

pub type Result<T> = std::result::Result<T, TodoError>;