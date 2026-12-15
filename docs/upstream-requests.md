# Wanted from `laravel/rust`

One line per thing this package would ask the framework for, with the evidence.

- Re-export `auth::user_id` (`laravel_http::auth::user_id` exists but `laravel` does not export it). Without it `Cancerbero` is generic over the user type `U: Authenticatable`, and so is every csgt package that needs the logged-in user's id from a middleware ([ADR 0002](decisions/0002-permission-names-from-handlers.md)).
- Name the permission in the HTML `401` page. The framework's error page shows only `401 Unauthorized`; PHP's showed ` (catalogs.users.edit)`. The name travels in the JSON `message` only (`tests/middleware.rs`, `the_401_body_names_the_permission_in_json_too`).
- `cache::forever` and deleting keys by prefix. Every entry needs a lifetime, so menus live 365 days, and invalidating a family of keys takes a version counter ([ADR 0005](decisions/0005-menu-cache-versioning.md)).
- List the names of registered migrations (`Migrations::by_name` is in the unexported `MigrationsInternals`). `csgt:adopt` reads them from `database/migrations` in `build.rs` instead ([ADR 0006](decisions/0006-adopt.md)).
- A seeder that takes parameters, or a way for a package to register one over data the application owns. The package exposes functions that the application's `#[seeder]`s call ([ADR 0004](decisions/0004-seeding-api.md)).
