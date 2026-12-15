mod common;

use csgt_cancerbero::adopt::MIGRATION_NAMES;
use laravel::db::{self, AssertSqlSafe};
use laravel::testing::prelude::*;

/// The tables in the order the PHP migrations leave them, parents first.
const TABLES: [&str; 10] = [
    "users",
    "modules",
    "permissions",
    "module_permissions",
    "roles",
    "role_module_permissions",
    "user_roles",
    "password_histories",
    "menus",
    "migrations",
];

async fn run(sql: &str) -> laravel::Result<()> {
    db::default_connection()?
        .query(AssertSqlSafe(sql.to_owned()))
        .statement()
        .await?;

    Ok(())
}

/// Replaces the test database by one a PHP application has: the tables `csgt/cancerbero` 8.x and
/// `laravel new` leave, built from the `SHOW CREATE TABLE` that `parity/cases/schema-final.php` recorded, and the
/// ledger of the ten PHP migrations in batch 1.
async fn php_database() -> laravel::Result<()> {
    for table in TABLES.iter().rev() {
        run(&format!("DROP TABLE IF EXISTS `{table}`")).await?;
    }

    let fixture = common::fixture("schema-final");
    for table in TABLES {
        run(fixture[table]["create"].as_str().expect("a CREATE TABLE statement")).await?;
    }
    // The test application's own migration stands for the PHP application's `users` migration.
    let own = "0001_01_01_000000_create_users_table";
    db::query!("INSERT INTO migrations (migration, batch) VALUES ({own}, 1)")
        .insert()
        .await?;
    for migration in fixture["migrations_ran"].as_array().expect("the ledger") {
        let migration = migration.as_str().expect("a migration name");
        db::query!("INSERT INTO migrations (migration, batch) VALUES ({migration}, 1)")
            .insert()
            .await?;
    }

    Ok(())
}

async fn ledger() -> laravel::Result<Vec<(String, i64)>> {
    db::query!("SELECT migration, batch FROM migrations ORDER BY id")
        .select()
        .await?
        .iter()
        .map(|row| Ok((row.try_get("migration")?, row.try_get("batch")?)))
        .collect()
}

#[laravel::test(app = common::create)]
async fn the_names_are_the_migrations_the_package_registers(_app: Application) -> laravel::Result<()> {
    let recorded: Vec<_> = ledger()
        .await?
        .into_iter()
        .map(|(name, _)| name)
        .filter(|name| name.starts_with("2014_12_15_"))
        .collect();

    assert_eq!(recorded, MIGRATION_NAMES);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn adopting_a_php_database_records_the_migrations_in_a_new_batch(app: Application) -> laravel::Result<()> {
    php_database().await?;

    app.command("csgt:adopt")
        .await
        .assert_successful()
        .assert_error_output_contains("Recorded 9 migrations");

    let rows = ledger().await?;
    assert_eq!(rows.len(), 11 + MIGRATION_NAMES.len());
    assert!(
        rows[..11].iter().all(|(_, batch)| *batch == 1),
        "the PHP rows stay as they were"
    );
    let adopted: Vec<_> = rows[11..].iter().map(|(name, batch)| (name.as_str(), *batch)).collect();
    assert_eq!(
        adopted,
        MIGRATION_NAMES.iter().map(|name| (*name, 2)).collect::<Vec<_>>()
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn migrate_has_nothing_left_to_run_after_adopting(app: Application) -> laravel::Result<()> {
    php_database().await?;
    app.command("csgt:adopt").await.assert_successful();
    let before = ledger().await?;

    app.command("migrate").await.assert_successful();

    assert_eq!(ledger().await?, before);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn adopting_twice_records_nothing_the_second_time(app: Application) -> laravel::Result<()> {
    php_database().await?;
    app.command("csgt:adopt").await.assert_successful();
    let before = ledger().await?;

    app.command("csgt:adopt")
        .await
        .assert_successful()
        .assert_error_output_contains("already recorded");

    assert_eq!(ledger().await?, before);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_database_the_rust_migrations_built_is_adopted_as_it_is(app: Application) -> laravel::Result<()> {
    // `datetime(6)` where PHP has `timestamp` is accepted (ADR 0003).
    db::query!("DELETE FROM migrations WHERE migration LIKE '2014_12_15_%'")
        .delete()
        .await?;

    app.command("csgt:adopt")
        .await
        .assert_successful()
        .assert_error_output_contains("Recorded 9 migrations");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_missing_table_stops_the_adoption(app: Application) -> laravel::Result<()> {
    php_database().await?;
    run("DROP TABLE menus").await?;
    let before = ledger().await?;

    app.command("csgt:adopt")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("menus: the table is missing");

    assert_eq!(ledger().await?, before);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_different_column_stops_the_adoption_and_is_named(app: Application) -> laravel::Result<()> {
    php_database().await?;
    run("ALTER TABLE roles MODIFY description varchar(10) NOT NULL").await?;
    let before = ledger().await?;

    app.command("csgt:adopt")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("roles: column `description` is")
        .assert_error_output_contains("varchar(10)")
        .assert_error_output_contains("Nothing was recorded");

    assert_eq!(ledger().await?, before);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn extra_columns_and_missing_indexes_are_differences_too(app: Application) -> laravel::Result<()> {
    php_database().await?;
    run("ALTER TABLE modules ADD COLUMN extra int NULL").await?;
    run("ALTER TABLE user_roles DROP FOREIGN KEY user_roles_role_id_foreign").await?;

    app.command("csgt:adopt")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("modules: column `extra` is not expected")
        .assert_error_output_contains("user_roles: foreign key `user_roles_role_id_foreign` is missing");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn users_need_the_active_column_and_nothing_else_of_theirs(app: Application) -> laravel::Result<()> {
    php_database().await?;
    // What an application's own `users` table may have more of is none of the package's business.
    run("ALTER TABLE users ADD COLUMN phone varchar(20) NULL").await?;
    app.command("csgt:adopt").await.assert_successful();

    php_database().await?;
    run("ALTER TABLE users DROP COLUMN active").await?;

    app.command("csgt:adopt")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("users: column `active` is missing");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn without_a_ledger_table_it_names_the_table(app: Application) -> laravel::Result<()> {
    php_database().await?;
    run("DROP TABLE migrations").await?;

    app.command("csgt:adopt")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("migrations: the table is missing");

    Ok(())
}
