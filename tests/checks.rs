mod common;

use csgt_cancerbero::Cancerbero;
use laravel::http::{Json, Request};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

type Acl = Cancerbero<common::User>;

/// What `parity/cases/permission-checks.php` records for a user, computed the Rust way.
async fn describe(request: Request) -> laravel::Result<Json<Value>> {
    let crud = Acl::crud_permissions(&request, "catalogs.users").await?;

    Ok(Json(json!({
        "can_users_index":Acl::can(&request, "catalogs.users.index").await?,
        "can_users_edit":Acl::can(&request, "catalogs.users.edit").await?,
        "can_sales_index":Acl::can(&request, "reports.sales.index").await?,
        "crud": { "create": crud.create, "update": crud.update, "destroy": crud.destroy },
        "is_god": Acl::is_god(&request).await?,
    })))
}

fn create() -> Application {
    common::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/describe", describe);
            });
        })
        .create()
}

/// Roles 1 (god, no grants), 2 (users index and create) and 3 (sales index), as the PHP case seeds them.
async fn seed_roles() -> laravel::Result<()> {
    for (id, name) in [(1, "god"), (2, "editor"), (3, "reporter")] {
        common::make_role_with_id(id, name).await?;
    }
    common::grant(2, &["catalogs.users.index", "catalogs.users.create"]).await?;
    common::grant(3, &["reports.sales.index"]).await
}

async fn describe_as(app: &Application, who: &str, role_ids: &[u64]) -> laravel::Result<Value> {
    let user = common::make_user(who).await?;
    common::assign(&user, role_ids).await?;

    Ok(app.get("/describe").acting_as(&user).await.assert_ok().json())
}

#[laravel::test(app = create)]
async fn a_guest_can_do_nothing(app: Application) -> laravel::Result<()> {
    let expected = common::fixture("permission-checks")["guest"].clone();

    app.get("/describe").await.assert_ok().assert_json(expected);

    Ok(())
}

#[laravel::test(app = create)]
async fn every_user_matches_what_php_answers(app: Application) -> laravel::Result<()> {
    seed_roles().await?;
    let expected = common::fixture("permission-checks");

    for (who, role_ids) in [
        ("nobody", vec![]),
        ("editor", vec![2]),
        ("god", vec![1]),
        ("editor_and_reporter", vec![2, 3]),
    ] {
        assert_eq!(describe_as(&app, who, &role_ids).await?, expected[who], "user `{who}`");
    }

    Ok(())
}

async fn show_god_role() -> String {
    Acl::god_role().to_string()
}

fn create_with_god_role_7() -> Application {
    common::configure()
        .with_env("CANCERBERO_GOD_ROLE", "7")
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/god-role", show_god_role);
            });
        })
        .create()
}

#[laravel::test(app = create_with_god_role_7)]
async fn the_god_role_is_configurable(app: Application) {
    app.get("/god-role").await.assert_ok().assert_see("7");
}

#[laravel::test(app = create_with_god_role_1)]
async fn the_god_role_is_one_unless_configured(app: Application) {
    let php = common::fixture("permission-checks")["god_role"].to_string();

    app.get("/god-role").await.assert_ok().assert_see(&php);
}

fn create_with_god_role_1() -> Application {
    common::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/god-role", show_god_role);
            });
        })
        .create()
}
