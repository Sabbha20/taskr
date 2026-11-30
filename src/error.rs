#[derive(Debug, thiserror::Error)]
pub enum TaskError {
    #[error("Task title cannot be empty")]
    EmptyTitle,
    #[error("Task {0} not found")]
    NotFound(u32),
    #[error("Invalid id: {0}")]
    ParseId(String),
    #[error("File Error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON Error: {0}")]
    Json(#[from] serde_json::Error),
}