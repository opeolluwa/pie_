use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct ApiResponse<T>
where
    T: Serialize + Sized,
{
    pub message: Option<String>,
    pub data: T,
}

impl<T> IntoResponse for ApiResponse<T>
where
    T: Serialize + Sized,
{
    fn into_response(self) -> axum::response::Response {
        let body = axum::Json(self);
        (axum::http::StatusCode::OK, body).into_response()
    }
}
