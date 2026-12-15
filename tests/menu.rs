#![cfg(feature = "menu")]

mod common;

use std::collections::BTreeMap;

use csgt_cancerbero::menu::{RoleMenuItem, menu_for_role, nodes};
use csgt_cancerbero::{Cancerbero, invalidate_menus, seed};
use laravel::db;
use laravel::http::{Json, Request};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

type Acl = Cancerbero<common::User>;

/// What `parity/cases/role-menu.php` set up: roles 1 to 4, the seeded menus, the extra grants, and users with roles.
async fn php_users() -> laravel::Result<BTreeMap<&'static str, common::User>> {
    for (id, name) in [(1, "god"), (2, "editor"), (3, "reporter"), (4, "mixed")] {
        common::make_role_with_id(id, name).await?;
    }
    seed::all(common::SAMPLE_SECTIONS).await?;
    seed::god().await?;
    common::grant(2, &["catalogs.users.index", "catalogs.users.create"]).await?;
    common::grant(3, &["reports.sales.index", "reports.history.index"]).await?;
    common::grant(
        4,
        &[
            "catalogs.roles.index",
            "index.index",
            "audit.index",
            "catalogs.users.index",
        ],
    )
    .await?;

    let mut users = BTreeMap::new();
    for (name, roles) in [
        ("nobody", vec![]),
        ("god", vec![1]),
        ("editor", vec![2]),
        ("reporter", vec![3]),
        ("editor_and_reporter", vec![2, 3]),
        ("mixed_and_editor", vec![4, 2]),
    ] {
        let user = common::make_user(name).await?;
        common::assign(&user, &roles).await?;
        users.insert(name, user);
    }

    Ok(users)
}

/// A menu row as PHP's `menuForRole()->toArray()` lists it.
fn php_item(item: &RoleMenuItem) -> Value {
    json!({
        "name": item.name,
        "route": item.route,
        "icon": item.icon,
        "parent_route": item.parent_route,
        "has_children": i32::from(item.has_children),
    })
}

/// Where the PHP case's routes lived.
fn url(route: &str) -> String {
    format!("http://localhost/{}", route.replace('.', "/"))
}

#[laravel::test(app = common::create)]
async fn the_menu_of_each_user_is_the_one_php_builds(_app: Application) -> laravel::Result<()> {
    let users = php_users().await?;
    let expected = common::fixture("role-menu");

    for (name, user) in &users {
        let menu: Vec<Value> = menu_for_role(user.id).await?.iter().map(php_item).collect();

        assert_eq!(Value::Array(menu), expected["users"][name]["menu"], "user `{name}`");
    }

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_nodes_of_each_user_are_the_ones_php_builds(_app: Application) -> laravel::Result<()> {
    let users = php_users().await?;
    let expected = common::fixture("role-menu");

    for (name, user) in &users {
        for current in [
            "catalogs.users.edit",
            "index.index",
            "reports.history.index",
            "dashboard",
        ] {
            let tree = nodes(user.id, Some(current), url, str::to_owned).await?;

            assert_eq!(
                serde_json::to_value(tree)?,
                expected["users"][name]["nodes"][current],
                "user `{name}` on `{current}`"
            );
        }
    }

    Ok(())
}

#[laravel::test(app = common::create)]
async fn no_current_permission_activates_nothing(_app: Application) -> laravel::Result<()> {
    let users = php_users().await?;

    let tree = nodes(users["god"].id, None, url, str::to_owned).await?;

    assert!(!serde_json::to_string(&tree)?.contains("\"active\":true"));
    assert_eq!(tree.len(), 3);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn labels_come_from_the_translator(_app: Application) -> laravel::Result<()> {
    let users = php_users().await?;

    let tree = nodes(users["editor"].id, None, url, |name| format!("T({name})")).await?;

    assert_eq!(tree[0].label, "T(Catálogos)");
    assert_eq!(tree[0].children[0].label, "T(Usuarios)");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_menu_is_cached_until_it_is_invalidated(_app: Application) -> laravel::Result<()> {
    let users = php_users().await?;
    let editor = users["editor"].id;
    assert_eq!(nodes(editor, None, url, str::to_owned).await?.len(), 1);

    common::grant(2, &["index.index"]).await?;
    assert_eq!(
        nodes(editor, None, url, str::to_owned).await?.len(),
        1,
        "the cached menu is served"
    );

    invalidate_menus().await?;
    assert_eq!(nodes(editor, None, url, str::to_owned).await?.len(), 2);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_menu_that_loops_is_empty_instead_of_an_error(_app: Application) -> laravel::Result<()> {
    let user = common::make_user("looped").await?;
    let role = common::make_role("looped").await?;
    common::assign(&user, &[role]).await?;
    common::grant(role, &["x"]).await?;
    // The route `x` is its own ancestor.
    db::query!("INSERT INTO menus (name, `order`, route, parent_route, has_children) VALUES ('X', 1, 'x', NULL, 1), ('X again', 2, 'x', 'x', 1)")
        .insert()
        .await?;

    assert!(nodes(user.id, None, url, str::to_owned).await?.is_empty());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_parent_chain_that_loops_ends(_app: Application) -> laravel::Result<()> {
    let user = common::make_user("looped").await?;
    let role = common::make_role("looped").await?;
    common::assign(&user, &[role]).await?;
    common::grant(role, &["a"]).await?;
    db::query!("INSERT INTO menus (name, `order`, route, parent_route, has_children) VALUES ('A', 1, 'a', 'b', 0), ('B', 1, 'b', 'a', 1)")
        .insert()
        .await?;

    let routes: Vec<_> = menu_for_role(user.id)
        .await?
        .into_iter()
        .map(|item| item.route)
        .collect();

    assert_eq!(routes, ["b", "a"]);

    Ok(())
}

// The handlers live under `menu::handlers`, which the request test configures as the handler prefix.
mod handlers {
    pub mod catalogs {
        pub mod users {
            use laravel::http::{Json, Request};
            use serde_json::Value;

            pub async fn edit(request: Request) -> laravel::Result<Json<Value>> {
                crate::show(request).await
            }
        }
    }
}

async fn show(request: Request) -> laravel::Result<Json<Value>> {
    let tree = Acl::menu_nodes(&request, url, str::to_owned).await?;

    Ok(Json(serde_json::to_value(tree)?))
}

fn create_with_routes() -> Application {
    common::configure()
        .with_env("CANCERBERO_HANDLER_PREFIX", "menu::handlers::")
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/catalogs/users/edit", handlers::catalogs::users::edit);
            });
        })
        .create()
}

#[laravel::test(app = create_with_routes)]
async fn a_handler_gets_the_nodes_of_the_logged_in_user_with_its_route_active(app: Application) -> laravel::Result<()> {
    let users = php_users().await?;
    let expected = common::fixture("role-menu");

    let nodes = app
        .get("/catalogs/users/edit")
        .acting_as(&users["mixed_and_editor"])
        .await
        .assert_ok()
        .json();

    assert_eq!(
        nodes,
        expected["users"]["mixed_and_editor"]["nodes"]["catalogs.users.edit"]
    );

    Ok(())
}

#[laravel::test(app = create_with_routes)]
async fn a_guest_has_no_menu(app: Application) -> laravel::Result<()> {
    app.get("/catalogs/users/edit").await.assert_ok().assert_json(json!([]));

    Ok(())
}
