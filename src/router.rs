use axum::routing::get;

use crate::{
    config::database::AppDatabase,
    handlers::health_check,
    services::task_service::{TaskService, TaskServiceExt},
    services::user_service::{UserService, UserServiceExt},
    state::AppState,
};

pub fn load_routes(database: &AppDatabase) -> axum::Router {
    // let services = AppState {
    //     user_service: UserService::new(database.connection.clone()),
    //     task_service: TaskService::new(database.connection.clone()),
    // };
    axum::Router::new().route("/health", get(health_check::health_check))
}
