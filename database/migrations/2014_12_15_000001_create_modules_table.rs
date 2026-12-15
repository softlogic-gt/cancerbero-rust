use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("modules", |table| {
            table.string("name").length(50).primary();
            table.string("description").length(50);
        })
        .await
}
