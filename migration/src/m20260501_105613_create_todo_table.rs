use sea_orm_migration::{
    prelude::{
        prelude::{time::serde::timestamp, uuid},
        *,
    },
    schema::*,
};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table("pie_tasks")
                    .if_not_exists()
                    .col(uuid("identifier").primary_key().not_null())
                    .col(string("title"))
                    .col(string_null("description"))
                    .col(timestamp("created_at").default(Expr::current_timestamp()))
                    .col(timestamp("updated_at").default(Expr::current_timestamp()))
                    .col(uuid("useer_identifier").not_null())
                    .col(timestamp_null("completed_at").default(Expr::current_timestamp()))
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_user_identifier")
                            .from("pie_tasks", "user_identifier")
                            .to("users", "identifier")
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table("pie_tasks").to_owned())
            .await
    }
}
