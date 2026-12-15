mod common;

use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// The table as `parity/run.sh` recorded it after every PHP migration, without the text and collation that depend on the server.
///
/// The one deliberate difference is the timestamp type: the schema builder writes `timestamps()` as
/// `datetime(6)` on MySQL where PHP wrote `timestamp` (ADR 0003), so the expectation says `datetime(6)`.
fn expected(table: &str) -> Value {
    let mut table = common::fixture("schema-final")[table].take();
    table.as_object_mut().expect("a table").remove("create");
    for column in table["columns"].as_array_mut().expect("columns") {
        let column = column.as_object_mut().expect("a column");
        column.remove("collation");
        if column["type"] == "timestamp" {
            column.insert("type".into(), json!("datetime(6)"));
        }
    }
    table
}

async fn assert_same_as_php(table: &str) -> laravel::Result<()> {
    let actual = common::describe(table).await?;

    assert_eq!(
        actual,
        expected(table),
        "table `{table}` differs from csgt/cancerbero 8.x"
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn modules_match_php(_app: Application) -> laravel::Result<()> {
    assert_same_as_php("modules").await
}

#[laravel::test(app = common::create)]
async fn permissions_match_php(_app: Application) -> laravel::Result<()> {
    assert_same_as_php("permissions").await
}

#[laravel::test(app = common::create)]
async fn module_permissions_match_php(_app: Application) -> laravel::Result<()> {
    assert_same_as_php("module_permissions").await
}

#[laravel::test(app = common::create)]
async fn roles_match_php(_app: Application) -> laravel::Result<()> {
    assert_same_as_php("roles").await
}

#[laravel::test(app = common::create)]
async fn role_module_permissions_match_php(_app: Application) -> laravel::Result<()> {
    assert_same_as_php("role_module_permissions").await
}

#[laravel::test(app = common::create)]
async fn user_roles_match_php(_app: Application) -> laravel::Result<()> {
    assert_same_as_php("user_roles").await
}

#[laravel::test(app = common::create)]
async fn password_histories_match_php(_app: Application) -> laravel::Result<()> {
    assert_same_as_php("password_histories").await
}

#[laravel::test(app = common::create)]
async fn menus_match_php(_app: Application) -> laravel::Result<()> {
    assert_same_as_php("menus").await
}

#[laravel::test(app = common::create)]
async fn users_gain_the_active_column(_app: Application) -> laravel::Result<()> {
    assert_same_as_php("users").await
}

#[laravel::test(app = common::create)]
async fn the_migrations_table_has_the_shape_php_uses(_app: Application) -> laravel::Result<()> {
    assert_same_as_php("migrations").await
}

#[test]
fn the_fixture_is_not_empty() {
    assert_ne!(common::fixture("schema-final")["roles"], json!(null));
}
