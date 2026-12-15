use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("role_module_permissions", |table| {
            table.id();
            table.foreign_id("role_id").constrained();
            table.string("module_permission");
            table.timestamps();
        })
        .await
}
