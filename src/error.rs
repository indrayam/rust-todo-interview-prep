use thiserror::Error;

use crate::model::TodoId;

/// Recoverable failures from the CLI or a storage backend.
#[derive(Debug, Error)]
pub enum Error {
    #[error("no todo with id {0}")]
    UnknownId(TodoId),
    #[error("failed to read or write the todo file: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to parse or write JSON: {0}")]
    Json(#[from] serde_json::Error),
}
