mod common;

use csgt_cancerbero::models::{Menu, Module, ModulePermission, Permission};
use csgt_cancerbero::seed;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// What `parity/cases/seeders.php` started from: roles 1 and 2, rows the seeders must replace, and
/// the grant of role 2 that they must leave alone.
async fn prepare() -> laravel::Result<()> {
    common::make_role_with_id(1, "god").await?;
    common::make_role_with_id(2, "editor").await?;
    db::query!("INSERT INTO modules (name, description) VALUES ('stale', 'stale')")
        .insert()
        .await?;
    db::query!("INSERT INTO permissions (name, parent, description) VALUES ('stale', NULL, 'stale')")
        .insert()
        .await?;
    db::query!("INSERT INTO module_permissions (name) VALUES ('stale.index')")
        .insert()
        .await?;
    db::query!("INSERT INTO menus (name, `order`, route, has_children) VALUES ('stale', 1, 'stale.index', 0)")
        .insert()
        .await?;
    db::query!(
        "INSERT INTO role_module_permissions (role_id, module_permission, created_at, updated_at)
         VALUES (1, 'stale.index', NOW(6), NOW(6)), (2, 'catalogs.users.index', NOW(6), NOW(6))"
    )
    .insert()
    .await?;

    Ok(())
}

/// The part of the snapshot the PHP seeders leave in the tables, keyed as in the fixture.
fn expected(stage: &str) -> Value {
    let mut tables = common::fixture("seeders")[stage].take();
    for (table, keys) in [
        ("modules", &["name"][..]),
        ("permissions", &["name"]),
        ("module_permissions", &["name"]),
        ("menus", &["id"]),
        ("role_module_permissions", &["module_permission", "role_id"]),
    ] {
        tables[table] = common::sorted(tables[table].take(), keys);
    }

    tables
}

#[laravel::test(app = common::create)]
async fn seeding_leaves_the_tables_php_leaves(_app: Application) -> laravel::Result<()> {
    prepare().await?;

    seed::all(common::SAMPLE_SECTIONS).await?;

    assert_eq!(common::snapshot().await?, expected("after_database"));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_god_seeder_grants_every_module_permission_to_the_god_role(_app: Application) -> laravel::Result<()> {
    prepare().await?;
    seed::all(common::SAMPLE_SECTIONS).await?;

    seed::god().await?;

    assert_eq!(common::snapshot().await?, expected("after_god"));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_god_seeder_can_run_twice(_app: Application) -> laravel::Result<()> {
    prepare().await?;
    seed::all(common::SAMPLE_SECTIONS).await?;

    seed::god().await?;
    seed::god().await?;

    assert_eq!(common::snapshot().await?, expected("after_god"));

    Ok(())
}

fn create_with_god_role_2() -> Application {
    common::configure().with_env("CANCERBERO_GOD_ROLE", "2").create()
}

#[laravel::test(app = create_with_god_role_2)]
async fn the_god_role_follows_the_configuration(_app: Application) -> laravel::Result<()> {
    common::make_role_with_id(1, "first").await?;
    common::make_role_with_id(2, "second").await?;
    seed::all(common::SAMPLE_SECTIONS).await?;

    seed::god().await?;

    let granted = db::query!("SELECT role_id, COUNT(*) AS total FROM role_module_permissions GROUP BY role_id")
        .select()
        .await?;
    assert_eq!(granted.len(), 1);
    assert_eq!(granted[0].try_get::<i64>("role_id")?, 2);
    assert_eq!(granted[0].try_get::<i64>("total")?, 23);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn each_seeder_runs_on_its_own(_app: Application) -> laravel::Result<()> {
    seed::permissions().await?;
    seed::modules(common::SAMPLE_SECTIONS).await?;
    seed::module_permissions(common::SAMPLE_SECTIONS).await?;
    seed::menus(common::SAMPLE_SECTIONS).await?;

    assert_eq!(Permission::all().await?.len(), 9);
    assert_eq!(Module::all().await?.len(), 7);
    assert_eq!(ModulePermission::all().await?.len(), 23);
    assert_eq!(Menu::all().await?.len(), 9);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn seeding_twice_gives_the_same_tables(_app: Application) -> laravel::Result<()> {
    seed::all(common::SAMPLE_SECTIONS).await?;
    let once = common::snapshot().await?;

    seed::all(common::SAMPLE_SECTIONS).await?;

    assert_eq!(common::snapshot().await?, once);
    assert_ne!(once["menus"], json!([]));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_god_seeder_needs_the_god_role_to_exist(_app: Application) -> laravel::Result<()> {
    seed::all(common::SAMPLE_SECTIONS).await?;

    assert!(seed::god().await.is_err());

    Ok(())
}
