use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Serialize, Deserialize, thiserror::Error)]
pub enum AppError {
    #[error("Environment read error: {0}")]
    EnvReadError(String),
    #[error("Failed to start the server due to: {0}")]
    StartupError(String),
}

impl AppError {
    pub fn status_code(&self) -> StatusCode {
        match self {
            AppError::EnvReadError(_) | AppError::StartupError(_) => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status_code = self.status_code();
        let body = Json(json!({"message": self.to_string(), "data": None::<String>}));

        (status_code, body).into_response()
    }
}
