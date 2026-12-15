use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("menus", |table| {
            table.id();
            table.string("name");
            table.integer("order");
            table.string("parent_route").nullable();
            table.string("route").nullable();
            table.string("icon").nullable();
            table.boolean("has_children").default(false);
            table.timestamps();
        })
        .await
}
