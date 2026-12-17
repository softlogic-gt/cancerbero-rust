# Using csgt-cancerbero

## Install

```toml
[dependencies]
csgt-cancerbero = { git = "https://github.com/softlogic-gt/cancerbero-rust", tag = "v0.3.0" }
```

```rust
// src/app.rs
.with_providers(|providers| {
    providers.add(csgt_cancerbero::CancerberoServiceProvider);
})
```

The provider registers the package's migrations and its `CancerberoConfig` section. The database must be MySQL and the application needs its own `users` table with a `bigint unsigned` `id` (the `user_roles` and `password_histories` foreign keys point at it) and a session guard for its `User` model. Its migration must sort before `2014_12_15_000001`; the default `0001_01_01_000000_create_users_table` does.

## Tables

`migrate` creates `modules`, `permissions`, `module_permissions`, `roles`, `role_module_permissions`, `user_roles`, `password_histories` and `menus`, and adds `users.active`. They have exactly the shape of a `csgt/cancerbero` 8.x database ([ADR 0003](decisions/0003-schema-strategy.md)). The models are in `csgt_cancerbero::models`: `Role`, `RoleModulePermission`, `UserRole` (keyed by `id`) and `Module`, `Permission`, `ModulePermission` (keyed by their `name`).

## Configuration

| Variable | Default | PHP |
|---|---|---|
| `CANCERBERO_GOD_ROLE` | `1` | `csgtcancerbero.backdoor_role` |
| `CANCERBERO_HANDLER_PREFIX` | `app::http::handlers::` | none: strips the part of the handler path that the permission name leaves out |

`csgtcancerbero.template` (a Blade layout) has no counterpart.

## Protecting routes

Name your user type once, then put `Acl::new()` after `Authenticate`:

```rust
use csgt_cancerbero::{Cancerbero, RoutePermission};
use laravel::auth::Authenticate;

type Acl = Cancerbero<User>;

route.middleware((Authenticate, Acl::new())).group(|route| {
    route.get("/catalogs/users", users::index);
    route.get("/catalogs/users/{user}/edit", users::edit);
    route.get("/catalogs/user-roles", user_roles::index).permission(Acl::requires("catalogs.user-roles.index"));
    route.get("/home", home::index).permission(Acl::requires("index.index"));
});
```

The permission of a route is the handler path without the prefix and with `::` as `.`: `app::http::handlers::catalogs::users::edit` needs `catalogs.users.edit`. Declare it with `.permission(Acl::requires(..))` when the rule gives the wrong name: names with hyphens, names that do not follow the folder, handlers of other crates, or a route that shares another route's permission. The declared name wins. A route with no name from the rule and no declaration gets a `401` that names its handler ([ADR 0002](decisions/0002-permission-names-from-handlers.md)).

A user without the permission gets `401` with the message `Missing permission (catalogs.users.edit)`. JSON requests (and routes in the `api` group) see it in `message`; the framework's HTML error page shows only `401 Unauthorized`. A guest that reaches `Acl` without `Authenticate` gets `401 Unauthenticated.` and never the name.

The god role is not special for routes, as in PHP: the role needs grants like any other.

## Checks in handlers

```rust
use csgt_cancerbero::Cancerbero;

pub async fn index(request: Request) -> laravel::Result<View> {
    let allowed = Cancerbero::<User>::can(&request, "catalogs.users.destroy").await?;
    let crud = Cancerbero::<User>::crud_permissions(&request, "catalogs.users").await?; // create, update, destroy
    let god = Cancerbero::<User>::is_god(&request).await?;
    // ...
}
```

`crud_permissions` checks `<module>.create`, `<module>.update` and `<module>.destroy` only; `edit` and `store` are not included, as in PHP. Guests are never allowed and never god. `Cancerbero::<User>::god_role()` returns the configured role id.

## CRUD screens (feature `crud`)

With `csgt-crud`, enable the feature (`csgt-cancerbero = { git = "...", features = ["crud"] }`) and bind the permissions after `CrudServiceProvider`:

```rust
use std::sync::Arc;
use csgt_cancerbero::CancerberoPermissions;
use csgt_crud::Permissions;

impl ServiceProvider for AppProvider {
    fn register(&self, app: &mut Registrar) {
        app.singleton_as(async |_| Ok(Arc::new(CancerberoPermissions::<User>::new()) as Arc<dyn Permissions>));
    }
}
```

A CRUD of module `catalogs.clients` then shows the create, edit and delete buttons from `catalogs.clients.create`, `.update` and `.destroy`, and answers `403` to what the user may not do. The god role may do everything; a guest, nothing. Route access (`index`, `store`, ...) stays with `Acl` ([ADR 0008](decisions/0008-crud-permissions-bridge.md)).

## Sections and seeders

Describe the application's modules once, as a constant (`Sections.php` in PHP):

```rust
use csgt_cancerbero::{MenuPermission, Permissions, Section};

pub const SECTIONS: &[Section] = &[
    Section::new("Inicio", "Inicio", "index", 1000).icon("fa fa-home").permissions(Permissions::Index),
    // No permissions: a menu header that groups the sections below it.
    Section::new("Catálogos", "", "catalogs", 2000).icon("fa fa-book").permissions(Permissions::None),
    Section::new("Usuarios", "Catálogos - Usuarios", "catalogs.users", 100).icon("fa fa-users").parent("catalogs"),
    Section::new("Exportar", "Reportes - Exportar", "reports.export", 200)
        .permissions(Permissions::Custom(&["index", "export"]))
        .menu_permission(MenuPermission::Permission("export")),
    Section::new("Bitácora", "Bitácora", "audit", 4000).permissions(Permissions::Index).menu_permission(MenuPermission::None),
];
```

`Section::new(name, description, module, menu_order)` has every permission (`ALL`: index, create, store, edit, update, destroy, data, detail) and a menu entry that links to `<module>.index`. `Permissions::{All, Index, Report, Custom, None}` pick the list (`ALL`, `INDEX`, `REPORT` are PHP's); `.menu_permission(..)` changes the permission the entry links to, or removes the entry.

Call the seeders from your own (`database/seeders`):

```rust
#[seeder(default)]
pub async fn database() -> laravel::Result<()> {
    csgt_cancerbero::seed::all(SECTIONS).await // modules, permissions, module permissions, menus
}

#[seeder]
pub async fn god() -> laravel::Result<()> {
    csgt_cancerbero::seed::god().await // role CANCERBERO_GOD_ROLE gets every module permission
}
```

`seed::modules`, `permissions`, `module_permissions` and `menus` run one table each. They replace the table's rows, so run them again after editing `SECTIONS` (and `god` after that, so the new permissions are granted). `seed::all` also discards the cached menus; it does not touch `role_module_permissions`. The god role must exist. For the initial god user see below.

## The initial god user

Replaces PHP's `InitialSeeder` ([ADR 0007](decisions/0007-god-user.md)). Once per project (planned for setup in the `csgt-utils` app template):

```shell
laravel csgt:god --init     # writes CSGT_GOD_ENABLED, CSGT_GOD_EMAIL and a random CSGT_GOD_PASSWORD into .env
laravel csgt:god --rotate   # new password; the other lines stay
```

The command prints where it wrote, never the password: read it from `.env`. Then seed, after the module permissions exist:

```rust
#[seeder]
pub async fn god_user() -> laravel::Result<()> {
    csgt_cancerbero::seed::god_user().await // roles 1 and 2, the user, its role, the god grants
}
```

| Variable | Default |
|---|---|
| `CSGT_GOD_ENABLED` | `true`. `false` makes the user inactive (`users.active = 0`) |
| `CSGT_GOD_EMAIL` | `sl@<project>.com.gt`, the slug of `APP_NAME` (`Mi Proyecto` gives `sl@mi-proyecto.com.gt`) |
| `CSGT_GOD_PASSWORD` | none; at least 16 characters, required while enabled |

Running the seeder again changes nothing; a new password in `.env` is hashed again. Login must reject inactive users (`csgt_cancerbero::god::is_active(user_id)` reads the flag). Mail to the god address (password reset) may not reach a mailbox.

## Role menu (feature `menu`)

```toml
csgt-cancerbero = { git = "https://github.com/softlogic-gt/cancerbero-rust", tag = "v0.3.0", features = ["menu"] }
```

`csgt_cancerbero::menu` builds the tree for `<csgt-layout :menu>` from `menus` and what the user's roles grant (a menu row is shown when its `route` is a granted `module_permission`; its ancestors are shown too).

```rust
// In a handler: the logged-in user, and the entry of this handler's route active.
let nodes = Cancerbero::<User>::menu_nodes(&request, |route| url_for(route), |name| t(name)).await?;
// Or by user id, with the permission of the current page:
let nodes = csgt_cancerbero::menu::nodes(user.id, Some("catalogs.users.edit"), url, label).await?;
```

`url` turns a menu route (`catalogs.users.index`) into a URL; `label` translates an entry's name. The entry whose route is the current permission with its last segment replaced by `index` (`catalogs.users.edit` selects `catalogs.users.index`) and its ancestors are `active`. A route that declared its permission with `Acl::requires(..)` should pass that name to `menu::nodes` itself. `menu::menu_for_role(user_id)` returns the rows without the cache.

A menu that can't be built (a route that is its own ancestor) is logged and comes out empty, never a `500`.

### Cached menus

Each user's menu is cached (365 days; PHP used `rememberForever`). After changing what menus depend on (`roles`, `user_roles`, `role_module_permissions`, `menus`), call:

```rust
csgt_cancerbero::invalidate_menus().await?;
```

It discards every user's cached menu without flushing the rest of the cache ([ADR 0005](decisions/0005-menu-cache-versioning.md)); `seed::all` calls it. Use the `database` or `redis` cache store in production: the `memory` store is per process, so a command can't invalidate a running server.

## Adopting a PHP database

On a database that `csgt/cancerbero` 8.x built, `migrate` would fail creating tables that exist. Run, once:

```shell
laravel csgt:adopt
```

It checks that every table has the shape the PHP migrations leave and records the package's nine migrations as run, in one new batch. If anything differs it records nothing, lists what differs and exits with `1`; fix the database and run it again. Of `users` only the `active` column is checked. Details in [ADR 0006](decisions/0006-adopt.md).

## Testing your application

The package reads `user_roles` and `role_module_permissions` through the default connection, so feature tests need a database (`refresh_database`). Insert the rows you need, or use the models.
