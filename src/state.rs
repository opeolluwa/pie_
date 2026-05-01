use crate::services::task_service::TaskService;
use crate::services::user_service::UserService;

pub struct AppState {
    pub user_service: UserService,
    pub task_service: TaskService,
}
