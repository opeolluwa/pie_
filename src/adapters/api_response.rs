use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T>
where
    T: Serialize + Sized,
{
    pub message: Option<String>,
    pub data: T,
}

