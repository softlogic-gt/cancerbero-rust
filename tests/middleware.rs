mod common;

use csgt_cancerbero::{Cancerbero, RoutePermission};
use laravel::auth::Authenticate;
use laravel::testing::prelude::*;

type Acl = Cancerbero<common::User>;

// The handlers live under `middleware::handlers`, which the tests configure as the handler prefix.
mod handlers {
    pub mod catalogs {
        pub mod users {
            pub async fn index() -> &'static str {
                "users"
            }
            pub async fn edit() -> &'static str {
                "edit user"
            }
        }
        pub mod user_roles {
            pub async fn index() -> &'static str {
                "user roles"
            }
        }
    }
    pub mod home {
        pub async fn index() -> &'static str {
            "home"
        }
    }
    pub mod reports {
        pub mod sales {
            pub async fn index() -> &'static str {
                "sales"
            }
            pub async fn export() -> &'static str {
                "export"
            }
        }
    }
}

// Handlers of another crate sit outside the prefix.
mod vendor {
    pub async fn dashboard() -> &'static str {
        "dashboard"
    }
}

fn create() -> Application {
    common::configure()
        .with_env("CANCERBERO_HANDLER_PREFIX", "middleware::handlers::")
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.middleware((Authenticate, Acl::new())).group(|route| {
                    route.get("/catalogs/users", handlers::catalogs::users::index);
                    route.get("/catalogs/users/edit", handlers::catalogs::users::edit);
                    route
                        .get("/catalogs/user-roles", handlers::catalogs::user_roles::index)
                        .permission(Acl::requires("catalogs.user-roles.index"));
                    route
                        .get("/home", handlers::home::index)
                        .permission(Acl::requires("index.index"));
                    route.get("/reports/sales", handlers::reports::sales::index);
                    route
                        .get("/reports/sales/export", handlers::reports::sales::export)
                        .permission(Acl::requires("reports.sales.index"));
                    route
                        .get("/vendor/dashboard", vendor::dashboard)
                        .permission(Acl::requires("vendor.dashboard.index"));
                    route.get("/vendor/unnamed", vendor::dashboard);
                });
                // Without `Authenticate`: PHP's `cancerbero` alone.
                route.middleware(Acl::new()).group(|route| {
                    route.get("/open/catalogs/users", handlers::catalogs::users::index);
                });
            });
        })
        .create()
}

/// The message of the JSON `401` that a user gets for a path.
async fn denial(app: &Application, path: &str, user: &common::User) -> String {
    let response = app.get(path).acting_as(user).header("accept", "application/json").await;

    response.assert_unauthorized();

    response.json()["message"].as_str().expect("a message").to_owned()
}

/// A user holding one role that is granted the permissions.
async fn user_with(permissions: &[&str]) -> laravel::Result<common::User> {
    let user = common::make_user("someone").await?;
    let role = common::make_role("role").await?;
    common::assign(&user, &[role]).await?;
    common::grant(role, permissions).await?;

    Ok(user)
}

#[laravel::test(app = create)]
async fn a_user_without_roles_gets_a_401_naming_the_permission(app: Application) -> laravel::Result<()> {
    let user = common::make_user("nobody").await?;

    let expected = common::fixture("middleware-401")["nobody"]["catalogs.users.index"]["body"]["message"].clone();

    // The framework's HTML error page shows only the status, so the name travels in the JSON message.
    app.get("/catalogs/users").acting_as(&user).await.assert_unauthorized();
    assert!(
        denial(&app, "/catalogs/users", &user)
            .await
            .ends_with(expected.as_str().unwrap())
    );

    Ok(())
}

#[laravel::test(app = create)]
async fn the_401_body_names_the_permission_in_json_too(app: Application) -> laravel::Result<()> {
    let user = common::make_user("nobody").await?;
    let expected = &common::fixture("middleware-401")["nobody"]["catalogs.users.edit"];

    app.get("/catalogs/users/edit")
        .acting_as(&user)
        .header("accept", "application/json")
        .await
        .assert_unauthorized()
        .assert_json_path_where("message", |message: String| {
            message.ends_with(expected["body"]["message"].as_str().unwrap())
        });

    Ok(())
}

#[laravel::test(app = create)]
async fn a_user_with_the_grant_gets_through(app: Application) -> laravel::Result<()> {
    let user = user_with(&["catalogs.users.index"]).await?;

    app.get("/catalogs/users")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("users");
    assert!(
        denial(&app, "/catalogs/users/edit", &user)
            .await
            .ends_with("(catalogs.users.edit)")
    );

    Ok(())
}

#[laravel::test(app = create)]
async fn the_god_role_is_not_special_for_routes(app: Application) -> laravel::Result<()> {
    let user = common::make_user("god").await?;
    let god = common::make_role("god").await?;
    common::assign(&user, &[god]).await?;

    app.get("/catalogs/users").acting_as(&user).await.assert_unauthorized();

    Ok(())
}

#[laravel::test(app = create)]
async fn a_declared_permission_beats_the_rule(app: Application) -> laravel::Result<()> {
    let by_rule = user_with(&["home.index"]).await?;
    assert!(denial(&app, "/home", &by_rule).await.ends_with("(index.index)"));

    let declared = common::make_user("declared").await?;
    let role = common::make_role("home").await?;
    common::assign(&declared, &[role]).await?;
    common::grant(role, &["index.index"]).await?;
    app.get("/home")
        .acting_as(&declared)
        .await
        .assert_ok()
        .assert_see("home");

    Ok(())
}

#[laravel::test(app = create)]
async fn hyphenated_names_are_declared(app: Application) -> laravel::Result<()> {
    let user = user_with(&["catalogs.user-roles.index"]).await?;

    app.get("/catalogs/user-roles")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("user roles");

    Ok(())
}

#[laravel::test(app = create)]
async fn two_routes_can_share_a_permission(app: Application) -> laravel::Result<()> {
    let user = user_with(&["reports.sales.index"]).await?;

    app.get("/reports/sales").acting_as(&user).await.assert_ok();
    app.get("/reports/sales/export")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("export");

    Ok(())
}

#[laravel::test(app = create)]
async fn handlers_outside_the_prefix_need_a_declared_permission(app: Application) -> laravel::Result<()> {
    let user = user_with(&["vendor.dashboard.index"]).await?;

    app.get("/vendor/dashboard").acting_as(&user).await.assert_ok();
    assert!(
        denial(&app, "/vendor/unnamed", &user)
            .await
            .contains("No permission is declared for the route (middleware::vendor::dashboard)")
    );

    Ok(())
}

#[laravel::test(app = create)]
async fn a_guest_never_learns_the_permission_name(app: Application) -> laravel::Result<()> {
    app.get("/catalogs/users")
        .header("accept", "application/json")
        .await
        .assert_unauthorized()
        .assert_dont_see("catalogs.users.index");
    app.get("/open/catalogs/users")
        .header("accept", "application/json")
        .await
        .assert_unauthorized()
        .assert_dont_see("catalogs.users.index");

    Ok(())
}
