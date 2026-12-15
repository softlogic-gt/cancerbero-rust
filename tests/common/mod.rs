#![allow(dead_code)]

use std::path::PathBuf;

use csgt_cancerbero::CancerberoServiceProvider;
use laravel::auth::{Authenticatable, RememberToken};
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::model::{Users, model};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

laravel::db::migrations!(fn app_migrations = "tests/database/migrations");

/// The application's own user model; the package never defines it.
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// An application with this package installed, a `users` table and a session guard, on a fresh MySQL database.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(CancerberoServiceProvider);
        })
        .with_migrations(app_migrations())
        .with_auth(|auth, _| {
            auth.session::<Users<User>>();
        })
        .refresh_database()
}

pub fn create() -> Application {
    configure().create()
}

/// A user of the test application.
pub async fn make_user(name: &str) -> laravel::Result<User> {
    let email = format!("{name}@example.com");

    laravel::model::create!(User {
        name,
        email,
        password: "password"
    })
    .await
}

pub async fn make_role(name: &str) -> laravel::Result<u64> {
    Ok(laravel::model::create!(csgt_cancerbero::models::Role {
        name,
        description: name
    })
    .await?
    .id)
}

/// A role with a chosen id: auto-increment counters survive the rollback that ends each test, so
/// the id `make_role` returns depends on which tests ran before on the same database.
pub async fn make_role_with_id(id: u64, name: &str) -> laravel::Result<u64> {
    laravel::db::query!("INSERT INTO roles (id, name, description) VALUES ({id}, {name}, {name})")
        .insert()
        .await?;

    Ok(id)
}

/// Assign roles to a user.
pub async fn assign(user: &User, role_ids: &[u64]) -> laravel::Result<()> {
    for role_id in role_ids {
        let user_id = user.id;
        laravel::db::query!("INSERT INTO user_roles (user_id, role_id) VALUES ({user_id}, {role_id})")
            .insert()
            .await?;
    }

    Ok(())
}

/// Grant a role permissions by name, such as `catalogs.users.index`.
pub async fn grant(role_id: u64, permissions: &[&str]) -> laravel::Result<()> {
    for &permission in permissions {
        laravel::db::query!(
            "INSERT INTO role_module_permissions (role_id, module_permission) VALUES ({role_id}, {permission})"
        )
        .insert()
        .await?;
    }

    Ok(())
}

/// The `output` that `parity/run.sh` recorded from the PHP package for this case.
pub fn fixture(case: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("parity/fixtures/{case}.json"));
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("missing fixture {}: {error}. Run parity/run.sh", path.display()));
    let mut fixture: Value = serde_json::from_str(&text).expect("fixture is valid JSON");

    fixture["output"].take()
}

/// Columns, indexes and foreign keys of a table, in the shape `parity/lib.php` records them.
pub async fn describe(table: &str) -> laravel::Result<Value> {
    csgt_cancerbero::adopt::describe(table).await
}

/// The sections of the sample application that the `seeders` and `role-menu` parity cases use
/// (`parity_sample_sections()` in `parity/lib.php`).
pub const SAMPLE_SECTIONS: &[csgt_cancerbero::Section] = {
    use csgt_cancerbero::{MenuPermission, Permissions, Section};

    &[
        Section::new("Inicio", "Inicio", "index", 1000)
            .icon("fa fa-home")
            .permissions(Permissions::Index),
        Section::new("Catálogos", "", "catalogs", 2000)
            .icon("fa fa-book")
            .permissions(Permissions::None),
        Section::new("Usuarios", "Catálogos - Usuarios", "catalogs.users", 100)
            .icon("fa fa-users")
            .parent("catalogs"),
        Section::new("Roles", "Catálogos - Roles", "catalogs.roles", 200)
            .icon("fa fa-key")
            .parent("catalogs"),
        Section::new("Reportes", "", "reports", 3000)
            .icon("fa fa-chart-bar")
            .permissions(Permissions::None),
        Section::new("Ventas", "Reportes - Ventas", "reports.sales", 100)
            .icon("fa fa-money-bill")
            .parent("reports")
            .permissions(Permissions::Report),
        Section::new("Exportar", "Reportes - Exportar", "reports.export", 200)
            .parent("reports")
            .permissions(Permissions::Custom(&["index", "export"]))
            .menu_permission(MenuPermission::Permission("export")),
        Section::new("Más", "", "reports.more", 250)
            .parent("reports")
            .permissions(Permissions::None),
        Section::new("Historial", "Reportes - Historial", "reports.history", 10)
            .icon("fa fa-history")
            .parent("reports.more")
            .permissions(Permissions::Index),
        Section::new("Bitácora", "Bitácora", "audit", 4000)
            .permissions(Permissions::Index)
            .menu_permission(MenuPermission::None),
    ]
};

/// A section as `parity_sample_sections()` lists it: `[name, description, module, menuOrder, icon,
/// parentModule, permissions, menuPermission]`, with `0` for no menu entry.
pub fn php_section(section: &csgt_cancerbero::Section) -> Value {
    json!([
        section.name,
        section.description,
        section.module,
        section.menu_order,
        section.icon,
        section.parent_module,
        section.permission_names(),
        section.menu_permission.name().map_or(json!(0), |name| json!(name)),
    ])
}

/// Rows sorted by the strings under `keys`, the way both PHP and Rust sides are compared (the
/// databases may order text differently).
pub fn sorted(rows: Value, keys: &[&str]) -> Value {
    let mut rows = rows.as_array().expect("an array of rows").clone();
    let key = |row: &Value| keys.iter().map(|key| row[key].to_string()).collect::<Vec<_>>();
    rows.sort_by_key(key);

    Value::Array(rows)
}

/// The seeded tables as `parity_rows()` in `parity/lib.php` reports them: timestamps as `*_set`, and
/// no `id` for `role_module_permissions`, whose ids depend on the order of `INSERT ... SELECT`.
pub async fn snapshot() -> laravel::Result<Value> {
    use csgt_cancerbero::models::{Menu, Module, ModulePermission, Permission, RoleModulePermission};

    let menus = Menu::all().await?;
    let grants = RoleModulePermission::all().await?;

    Ok(json!({
        "modules": sorted(json!(Module::all().await?.iter().map(|row| json!({"name": row.name, "description": row.description})).collect::<Vec<_>>()), &["name"]),
        "permissions": sorted(json!(Permission::all().await?.iter().map(|row| json!({"name": row.name, "parent": row.parent, "description": row.description})).collect::<Vec<_>>()), &["name"]),
        "module_permissions": sorted(json!(ModulePermission::all().await?.iter().map(|row| json!({"name": row.name})).collect::<Vec<_>>()), &["name"]),
        "menus": sorted(json!(menus.iter().map(|row| json!({
            "id": row.id,
            "name": row.name,
            "order": row.order,
            "parent_route": row.parent_route,
            "route": row.route,
            "icon": row.icon,
            "has_children": i32::from(row.has_children),
            "created_at_set": row.created_at.is_some(),
            "updated_at_set": row.updated_at.is_some(),
        })).collect::<Vec<_>>()), &["id"]),
        "role_module_permissions": sorted(json!(grants.iter().map(|row| json!({
            "role_id": row.role_id,
            "module_permission": row.module_permission,
            "created_at_set": row.created_at.is_some(),
            "updated_at_set": row.updated_at.is_some(),
        })).collect::<Vec<_>>()), &["module_permission", "role_id"]),
    }))
}
