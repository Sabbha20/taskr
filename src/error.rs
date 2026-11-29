use std::fmt;

#[derive(Debug)]
pub enum TaskError {
    EmptyTitle,
    NotFound(u32),
    ParseId(String),
    Io(std::io::Error),
    Json(serde_json::Error),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskError::EmptyTitle => write!(f, "Task title cannot be empty"),
            TaskError::NotFound(id) => write!(f, "Task {id} not found"),
            TaskError::ParseId(text) => write!(f, "Invalid id: {text}"),
            TaskError::Io(e) => write!(f, "File Error: {e}"),
            TaskError::Json(e) => write!(f, "JSON Error: {e}"),
        }
    }
}

impl From<std::io::Error> for TaskError {
    fn from(e: std::io::Error) -> Self {
        TaskError::Io(e)
    }
}

impl From<serde_json::Error> for TaskError {
    fn from(e: serde_json::Error) -> Self {
        TaskError::Json(e)
    }
}

impl std::error::Error for TaskError {}