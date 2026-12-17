#![cfg(feature = "crud")]

mod common;

use csgt_cancerbero::CancerberoPermissions;
use csgt_cancerbero::models::Role;
use csgt_crud::{Crud, Field, INDEX_MEDIA_TYPE, Permissions};
use laravel::auth::Authenticate;
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::Request;
use laravel::routing::Params;
use laravel::testing::prelude::*;
use serde_json::Value;
use std::sync::Arc;

/// What an application does: bind the cancerbero answer after the crud provider.
struct Bind;

impl ServiceProvider for Bind {
    fn register(&self, app: &mut Registrar) {
        app.singleton_as(async |_| Ok(Arc::new(CancerberoPermissions::<common::User>::new()) as Arc<dyn Permissions>));
    }
}

fn crud() -> Crud<Role> {
    Crud::new()
        .title("Clients")
        .module("catalogs.clients")
        .field(Field::text("id").label("Id"))
        .field(Field::text("name").label("Name"))
        .field(Field::text("description").label("Description"))
}

fn serve() -> Application {
    common::configure()
        .with_providers(|providers| {
            providers.add(csgt_crud::CrudServiceProvider);
            providers.add(Bind);
        })
        .with_envs([("CRUD_LOCALE", "en")])
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.middleware(Authenticate).group(|route| {
                    let crud = Arc::new(crud());
                    let this = crud.clone();
                    route.get("/clients", async move |request: Request| this.index(&request).await);
                    let this = crud.clone();
                    route.post("/clients", async move |request: Request| this.store(&request).await);
                    let this = crud.clone();
                    route.put(
                        "/clients/{id}",
                        async move |Params(id): Params<String>, request: Request| this.update(&request, &id).await,
                    );
                    let this = crud;
                    route.delete(
                        "/clients/{id}",
                        async move |Params(id): Params<String>, request: Request| this.destroy(&request, &id).await,
                    );
                });
            });
        })
        .create()
}

async fn user_with(name: &str, role: u64, grants: &[&str]) -> laravel::Result<common::User> {
    let user = common::make_user(name).await?;
    common::make_role_with_id(role, name).await?;
    common::assign(&user, &[role]).await?;
    common::grant(role, grants).await?;

    Ok(user)
}

/// Which of the create, edit and delete buttons the listing shows to `user`.
async fn buttons(app: &Application, user: &common::User) -> (bool, bool, bool) {
    let schema: Value = app
        .get("/clients")
        .acting_as(user)
        .header("accept", INDEX_MEDIA_TYPE)
        .await
        .json();

    (
        !schema["createUrl"].is_null(),
        !schema["editUrl"].is_null(),
        !schema["deleteUrl"].is_null(),
    )
}

async fn row() -> laravel::Result<()> {
    laravel::db::query!("INSERT INTO roles (id, name, description) VALUES (99, 'Acme', 'Acme')")
        .insert()
        .await?;

    Ok(())
}

#[laravel::test(app = serve)]
async fn a_user_with_only_index_sees_no_buttons_and_cannot_write(app: Application) -> laravel::Result<()> {
    row().await?;
    let user = user_with("reader", 10, &["catalogs.clients.index"]).await?;

    assert_eq!(buttons(&app, &user).await, (false, false, false));
    app.post("/clients")
        .acting_as(&user)
        .form([("name", "x"), ("description", "x")])
        .await
        .assert_status(403);
    app.put("/clients/99")
        .acting_as(&user)
        .form([("name", "x"), ("description", "x")])
        .await
        .assert_status(403);
    app.delete("/clients/99").acting_as(&user).await.assert_status(403);

    Ok(())
}

#[laravel::test(app = serve)]
async fn create_and_store_let_a_user_create_but_not_delete(app: Application) -> laravel::Result<()> {
    row().await?;
    let user = user_with(
        "creator",
        10,
        &[
            "catalogs.clients.index",
            "catalogs.clients.create",
            "catalogs.clients.store",
        ],
    )
    .await?;

    assert_eq!(buttons(&app, &user).await, (true, false, false));
    app.post("/clients")
        .acting_as(&user)
        .form([("name", "New"), ("description", "New")])
        .await
        .assert_redirect();
    app.delete("/clients/99").acting_as(&user).await.assert_status(403);

    Ok(())
}

#[laravel::test(app = serve)]
async fn the_god_role_can_do_everything_without_grants(app: Application) -> laravel::Result<()> {
    row().await?;
    let user = user_with("god", 1, &[]).await?;

    assert_eq!(buttons(&app, &user).await, (true, true, true));
    app.delete("/clients/99").acting_as(&user).await.assert_redirect();

    Ok(())
}

#[laravel::test(app = serve)]
async fn a_user_without_the_module_gets_nothing(app: Application) -> laravel::Result<()> {
    row().await?;
    let user = user_with(
        "other",
        10,
        &["reports.sales.index", "reports.sales.create", "reports.sales.destroy"],
    )
    .await?;

    assert_eq!(buttons(&app, &user).await, (false, false, false));
    app.delete("/clients/99").acting_as(&user).await.assert_status(403);

    Ok(())
}
