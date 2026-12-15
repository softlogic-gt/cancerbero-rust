use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("module_permissions", |table| {
            table.string("name").primary();
        })
        .await
}
