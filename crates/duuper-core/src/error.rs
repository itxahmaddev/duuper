use serde::Serialize;
use ts_rs::TS;

/// Stable error codes shared with the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export)]
pub enum ErrorCode {
    AppNotFound,
    UnsupportedApp,
    ProfileRunning,
    PathOutsideHome,
    SpawnFailed,
    RecipeInvalid,
    InvalidInput,
    NotFound,
    Io,
}

#[derive(Debug, Clone, Serialize, thiserror::Error, TS)]
#[error("{message}")]
#[ts(export)]
pub struct AppError {
    pub code: ErrorCode,
    pub message: String,
}

impl AppError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn invalid(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::InvalidInput, message)
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        Self::new(ErrorCode::Io, e.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        Self::new(ErrorCode::Io, format!("invalid JSON: {e}"))
    }
}

pub type Result<T> = std::result::Result<T, AppError>;
