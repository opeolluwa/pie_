use crate::adapters::api_response::ApiResponse;

pub async fn health_check() -> ApiResponse<String> {
    ApiResponse {
        message: Some("Health check successful".to_string()),
        ..Default::default()
    }
}
