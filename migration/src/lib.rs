pub use sea_orm_migration::prelude::*;

mod m20260501_105556_create_user_table;
mod m20260501_105613_create_todo_table;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260501_105556_create_user_table::Migration),
            Box::new(m20260501_105613_create_todo_table::Migration),
        ]
    }
}
