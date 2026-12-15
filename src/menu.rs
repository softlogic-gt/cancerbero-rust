//! The sidebar menu a user's roles allow: `Csgt\Utils\Menu::menuForRole()` and `nodes()`.

use std::collections::HashSet;

use laravel::cache;
use laravel::db;
use serde::{Deserialize, Serialize};

pub use csgt_menu::Node;

use crate::menu_cache;

/// A row of `menus` that a user's roles show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleMenuItem {
    pub name: String,
    pub route: String,
    pub icon: Option<String>,
    pub parent_route: Option<String>,
    pub has_children: bool,
}

/// The menu rows that the roles of the user grant, and all their ancestors, ordered by
/// `parent_route` and `order` (`Menu::menuForRole()`).
///
/// A row is granted when its `route` is a `module_permission` of one of the user's roles. This
/// reads the database every time; [`nodes`] caches it.
///
/// # Errors
///
/// Fails when the database can't be queried.
pub async fn menu_for_role(user_id: u64) -> laravel::Result<Vec<RoleMenuItem>> {
    let granted: HashSet<String> = db::query!(
        "SELECT DISTINCT role_module_permissions.module_permission AS permission FROM role_module_permissions
         JOIN user_roles ON user_roles.role_id = role_module_permissions.role_id
         WHERE user_roles.user_id = {user_id}"
    )
    .select()
    .await?
    .iter()
    .map(|row| row.try_get("permission"))
    .collect::<laravel::Result<_>>()?;

    let rows = db::query!(
        "SELECT name, route, icon, parent_route, has_children FROM menus
         WHERE route IS NOT NULL ORDER BY parent_route, `order`, id"
    )
    .select()
    .await?;

    let mut menu = Vec::with_capacity(rows.len());
    for row in &rows {
        menu.push(RoleMenuItem {
            name: row.try_get("name")?,
            route: row.try_get("route")?,
            icon: row.try_get("icon")?,
            parent_route: row.try_get("parent_route")?,
            has_children: row.try_get("has_children")?,
        });
    }

    let mut wanted: HashSet<&str> = HashSet::new();
    for item in menu.iter().filter(|item| granted.contains(&item.route)) {
        wanted.insert(&item.route);
        let mut parent = item.parent_route.as_deref();
        // Stops at a route already wanted, which also ends a parent chain that loops.
        while let Some(route) = parent.filter(|route| wanted.insert(route)) {
            parent = menu
                .iter()
                .find(|item| item.route == route)
                .and_then(|item| item.parent_route.as_deref());
        }
    }

    let mut shown: Vec<RoleMenuItem> = Vec::new();
    for item in menu.iter().filter(|item| wanted.contains(item.route.as_str())) {
        if !shown.contains(item) {
            shown.push(item.clone());
        }
    }

    Ok(shown)
}

/// The tree for `<csgt-layout :menu>` that the user's roles allow (`Menu::nodes()`).
///
/// `current` is the permission name of the page being shown, such as `catalogs.users.edit`: the
/// entry named like it with its last segment replaced by `index` (`catalogs.users.index`) is
/// active, and so are its ancestors. `url` turns an entry's route into its URL and `label` translates its name.
///
/// The user's menu is cached, under a version that [`invalidate_menus`](crate::invalidate_menus)
/// bumps. A menu that can't be built (a route that is its own ancestor) is logged and
/// comes out empty: a broken menu row never turns a page into a `500`.
///
/// # Errors
///
/// Fails when the database or the cache does.
pub async fn nodes(
    user_id: u64,
    current: Option<&str>,
    url: impl Fn(&str) -> String,
    label: impl Fn(&str) -> String,
) -> laravel::Result<Vec<Node>> {
    let key = format!("csgt-cancerbero:menu:{}:{user_id}", menu_cache::version().await?);
    let menu: Vec<RoleMenuItem> =
        cache::remember(&key, menu_cache::lifetime(), async || menu_for_role(user_id).await).await?;

    let items: Vec<_> = menu
        .into_iter()
        .map(|item| {
            let entry = csgt_menu::MenuItem::by_route(item.route, item.parent_route, item.name, item.has_children);

            match item.icon {
                Some(icon) => entry.icon(icon),
                None => entry,
            }
        })
        .collect();
    let selected = current
        .and_then(|permission| permission.rsplit_once('.'))
        .map(|(module, _)| format!("{module}.index"));

    Ok(
        csgt_menu::nodes(&items, selected.as_deref(), url, label).unwrap_or_else(|error| {
            tracing::error!(user_id, %error, "the menu can't be built; rendering none");

            Vec::new()
        }),
    )
}
