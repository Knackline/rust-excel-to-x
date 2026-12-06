use std::path::PathBuf;

/// Errors returned while converting an Excel file.
#[derive(Debug, thiserror::Error)]
pub enum ExcelToError {
    #[error("File does not exist: {}", .0.display())]
    NotFound(PathBuf),

    #[error("File is not readable: {}", .0.display())]
    NotReadable(PathBuf),

    #[error("Invalid file type: {}", .0.display())]
    InvalidType(PathBuf),

    #[error("Failed to parse spreadsheet: {0}")]
    Parse(String),

    #[error("Failed to serialize JSON: {0}")]
    Json(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, ExcelToError>;
