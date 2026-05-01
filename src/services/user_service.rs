use std::sync::Arc;

use sea_orm::DatabaseConnection;

pub struct UserService {
    db_connection: Arc<DatabaseConnection>,
}

pub(crate) trait UserServiceExt {
    fn new(db_connection: Arc<DatabaseConnection>) -> Self;
}

impl UserServiceExt for UserService {
    fn new(db_connection: Arc<DatabaseConnection>) -> Self {
        UserService { db_connection }
    }
}
