use serde::Serialize;
use thiserror::Error;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    Message(String),
    #[error("unavailable: {0}")]
    Unavailable(String),
    #[error("permission required: {0}")]
    Permission(String),
    #[error("unsupported on this platform: {0}")]
    Unsupported(String),
    #[error("storage error: {0}")]
    Storage(String),
    #[error("invalid argument: {0}")]
    Invalid(String),
    #[error("confirmation required for {0}")]
    ConfirmationRequired(String),
    #[error("process control is disabled in settings")]
    ProcessControlDisabled,
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

impl AppError {
    pub fn message(msg: impl Into<String>) -> Self {
        Self::Message(msg.into())
    }
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("AppError", 2)?;
        let kind = match self {
            Self::Message(_) => "message",
            Self::Unavailable(_) => "unavailable",
            Self::Permission(_) => "permission",
            Self::Unsupported(_) => "unsupported",
            Self::Storage(_) => "storage",
            Self::Invalid(_) => "invalid",
            Self::ConfirmationRequired(_) => "confirmationRequired",
            Self::ProcessControlDisabled => "processControlDisabled",
            Self::Io(_) => "io",
            Self::Json(_) => "json",
            Self::Sqlite(_) => "sqlite",
        };
        state.serialize_field("kind", kind)?;
        state.serialize_field("message", &self.to_string())?;
        state.end()
    }
}

impl From<anyhow::Error> for AppError {
    fn from(value: anyhow::Error) -> Self {
        Self::Message(value.to_string())
    }
}
