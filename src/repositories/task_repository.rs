use std::sync::Arc;

use sea_orm::DatabaseConnection;

pub struct TaskRepository {
    db_connection: Arc<DatabaseConnection>,
}

pub(crate) trait TaskRepositoryExt {
    fn new(db_connection: Arc<DatabaseConnection>) -> Self;
}


impl TaskRepositoryExt for  TaskRepository {
    fn new(db_connection: Arc<DatabaseConnection>) -> Self {
        TaskRepository { db_connection }
    }
}