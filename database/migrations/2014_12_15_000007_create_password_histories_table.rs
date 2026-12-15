use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("password_histories", |table| {
            table.id();
            table.foreign_id("user_id").constrained();
            table.string("password");
            table.timestamps();
        })
        .await
}
