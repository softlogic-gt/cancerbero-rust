use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_roles", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete().cascade_on_update();
            table.foreign_id("role_id").constrained().restrict_on_delete().cascade_on_update();
            table.timestamps();

            table.unique(["user_id", "role_id"]);
        })
        .await
}
