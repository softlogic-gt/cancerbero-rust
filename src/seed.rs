//! Seeders for the tables that describe the application's access: what `csgt/ui` generates as
//! `ModulesSeeder`, `PermissionsSeeder`, `ModulePermissionsSeeder`, `MenuSeeder`, `GodSeeder` and
//! `DatabaseSeeder`.
//!
//! The application keeps its [`Section`]s in a constant and calls these from its own seeders:
//!
//! ```ignore
//! #[seeder(default)]
//! pub async fn database() -> laravel::Result<()> {
//!     csgt_cancerbero::seed::all(SECTIONS).await
//! }
//!
//! #[seeder]
//! pub async fn god() -> laravel::Result<()> {
//!     csgt_cancerbero::seed::god().await
//! }
//! ```
//!
//! Each one replaces what its table holds, so running them again gives the same tables.

use laravel::db::{self, values};

use crate::menu_cache::invalidate_menus;
use crate::{Cancerbero, GodConfig, Section};

/// The fixed list of permissions: name, parent and description (Spanish, as in PHP).
const PERMISSIONS: [(&str, Option<&str>, &str); 9] = [
    ("index", None, "Ver"),
    ("create", None, "Crear"),
    ("store", Some("create"), "Guardar"),
    ("edit", None, "Editar"),
    ("update", Some("edit"), "Actualizar"),
    ("destroy", None, "Borrar"),
    ("data", Some("index"), "Obtener datos"),
    ("detail", Some("edit"), "Obtener datos edición"),
    ("show", None, "Información"),
];

/// `DatabaseSeeder`: modules, permissions, module permissions and menus, then discards the cached
/// menus. It does not touch `role_module_permissions`; see [`god`].
///
/// # Errors
///
/// Fails when the database or the cache does.
pub async fn all(sections: &[Section]) -> laravel::Result<()> {
    modules(sections).await?;
    permissions().await?;
    module_permissions(sections).await?;
    menus(sections).await?;

    invalidate_menus().await
}

/// `ModulesSeeder`: one module per section that has permissions.
///
/// # Errors
///
/// Fails when the database does.
pub async fn modules(sections: &[Section]) -> laravel::Result<()> {
    db::table("modules").truncate().await?;

    let rows: Vec<_> = sections
        .iter()
        .filter(|section| !section.is_header())
        .map(|section| values! { name: section.module, description: section.description })
        .collect();

    insert("modules", rows).await
}

/// `PermissionsSeeder`: the fixed list of permissions.
///
/// # Errors
///
/// Fails when the database does.
pub async fn permissions() -> laravel::Result<()> {
    db::table("permissions").truncate().await?;

    let rows: Vec<_> = PERMISSIONS
        .iter()
        .map(|&(name, parent, description)| values! { name: name, parent: parent, description: description })
        .collect();

    insert("permissions", rows).await
}

/// `ModulePermissionsSeeder`: `<module>.<permission>` for each permission of each section.
///
/// PHP also reads a numeric permission as an index into something it never defines, so that case
/// has no counterpart.
///
/// # Errors
///
/// Fails when the database does.
pub async fn module_permissions(sections: &[Section]) -> laravel::Result<()> {
    db::table("module_permissions").truncate().await?;

    let rows: Vec<_> = sections
        .iter()
        .flat_map(Section::module_permissions)
        .map(|name| values! { name: name })
        .collect();

    insert("module_permissions", rows).await
}

/// `MenuSeeder`: one entry per section that has a menu permission. A header's `has_children` is true.
///
/// This does not discard the cached menus; [`all`] does.
///
/// # Errors
///
/// Fails when the database does.
pub async fn menus(sections: &[Section]) -> laravel::Result<()> {
    db::table("menus").truncate().await?;

    let now = laravel::now();
    let rows: Vec<_> = sections
        .iter()
        .filter_map(|section| {
            Some(values! {
                name: section.name,
                order: section.menu_order,
                parent_route: section.parent_module,
                route: section.menu_route()?,
                icon: section.icon,
                has_children: section.is_header(),
                created_at: now.clone(),
                updated_at: now.clone(),
            })
        })
        .collect();

    insert("menus", rows).await
}

/// `GodSeeder`: the god role (`CANCERBERO_GOD_ROLE`, 1 by default) ends up with exactly one grant per
/// module permission. The role must exist.
///
/// PHP deletes the role's grants and inserts them all again; this adds the missing ones first
/// and then removes the ones that name no module permission, so grants that stay keep their rows
/// and a failure (a missing role) leaves the old grants. It is not a transaction: the statements
/// in `seed::all` truncate tables, which MySQL commits, and `laravel-rust` tests then lose their own.
///
/// # Errors
///
/// Fails when the database does.
pub async fn god() -> laravel::Result<()> {
    let role = Cancerbero::<()>::god_role();

    db::query!(
        "INSERT INTO role_module_permissions (role_id, module_permission, created_at, updated_at)
         SELECT {role}, module_permissions.name, NOW(6), NOW(6) FROM module_permissions
         WHERE NOT EXISTS (
             SELECT 1 FROM role_module_permissions AS granted
             WHERE granted.role_id = {role} AND granted.module_permission = module_permissions.name
         )"
    )
    .statement()
    .await?;

    db::query!(
        "DELETE FROM role_module_permissions
         WHERE role_id = {role} AND module_permission NOT IN (SELECT name FROM module_permissions)"
    )
    .delete()
    .await?;

    Ok(())
}

/// The Rust `InitialSeeder` ([ADR 0007](../docs/decisions/0007-god-user.md)): roles 1 `Backdoor` and
/// 2 `User`, the god user, its role, and the god grants (as [`god`]). Running it again changes nothing.
///
/// The user's login is `CSGT_GOD_EMAIL` (default `sl@<project>.com.gt`), its name `APP_NAME` and its password
/// the hash of `CSGT_GOD_PASSWORD`, hashed again only when it no longer matches. It is active when
/// `CSGT_GOD_ENABLED` is true (the default). Run `csgt:god --init` first to create the variables.
/// Needs `seed::module_permissions` to have run, or the grants are empty.
///
/// # Errors
///
/// Fails, without writing anything, when the user is enabled and the password is missing or has
/// fewer than 16 characters; and when the database does.
pub async fn god_user() -> laravel::Result<()> {
    let config = laravel::config().section::<GodConfig>().clone();
    let password = match config.password.as_deref().filter(|password| !password.is_empty()) {
        Some(password) if password.len() >= 16 => Some(password),
        Some(_) if config.enabled => return Err(refuse("CSGT_GOD_PASSWORD needs at least 16 characters")),
        None if config.enabled => {
            return Err(refuse(
                "CSGT_GOD_PASSWORD is required while CSGT_GOD_ENABLED is true; run `csgt:god --init`",
            ));
        }
        _ => None,
    };
    let email = config.email();
    let name = laravel::config().app.name.clone();
    let active = config.enabled;

    for (id, role, description) in [
        (1_u64, "Backdoor", "Rol Backdoor"),
        (2, "User", "Default end user role"),
    ] {
        db::query!(
            "INSERT IGNORE INTO roles (id, name, description, created_at, updated_at) VALUES ({id}, {role}, {description}, NOW(6), NOW(6))"
        )
        .statement()
        .await?;
    }

    let existing = db::query!("SELECT id, password FROM users WHERE email = {email}")
        .select_one()
        .await?;
    let user_id = match existing {
        Some(row) => {
            let id: u64 = row.try_get("id")?;
            let stored: String = row.try_get("password")?;
            let hashed = match password {
                Some(password) if !laravel::hash::check(password, &stored).await => {
                    Some(laravel::hash::make(password).await?.into_string())
                }
                _ => None,
            };
            let hashed = hashed.unwrap_or(stored);
            db::query!(
                "UPDATE users SET name = {name}, password = {hashed}, active = {active}, updated_at = NOW(6) WHERE id = {id}"
            )
            .update()
            .await?;

            id
        }
        None => {
            // Without a password (disabled) the account gets one nobody knows.
            let hashed = laravel::hash::make(password.map_or_else(|| laravel::str::random(32), str::to_owned))
                .await?
                .into_string();

            db::query!(
                "INSERT INTO users (name, email, password, active, created_at, updated_at) VALUES ({name}, {email}, {hashed}, {active}, NOW(6), NOW(6))"
            )
            .insert()
            .await?
            .last_insert_id()?
            .and_then(|id| u64::try_from(id).ok())
            .ok_or_else(|| laravel::abort_with(500, "the god user was not created"))?
        }
    };

    let role = Cancerbero::<()>::god_role();
    db::query!(
        "INSERT INTO user_roles (user_id, role_id, created_at, updated_at)
         SELECT {user_id}, {role}, NOW(6), NOW(6) FROM DUAL
         WHERE NOT EXISTS (SELECT 1 FROM user_roles WHERE user_id = {user_id} AND role_id = {role})"
    )
    .statement()
    .await?;

    self::god().await
}

/// An error that never carries the password.
fn refuse(message: &str) -> laravel::Error {
    laravel::abort_with(500, message)
}

/// Inserts rows unless there are none: an insert of no rows is an error.
async fn insert(table: &str, rows: Vec<db::Values>) -> laravel::Result<()> {
    if !rows.is_empty() {
        db::table(table).insert(rows).await?;
    }

    Ok(())
}
