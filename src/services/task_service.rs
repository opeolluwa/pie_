use std::sync::Arc;

use sea_orm::DatabaseConnection;

use crate::repositories::task_repository::{TaskRepository, TaskRepositoryExt};

pub struct TaskService {
    task_repo: TaskRepository,
}

pub(crate) trait TaskServiceExt {
    fn new(db_connection: Arc<DatabaseConnection>) -> Self;
}

impl TaskServiceExt for TaskService {
    fn new(db_connection: Arc<DatabaseConnection>) -> Self {
        TaskService {
            task_repo: TaskRepository::new(db_connection),
        }
    }
}
