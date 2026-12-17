# Changelog

All notable changes to this package are documented here. Versions follow the `laravel-rust` minor they support (`0.3.x` ↔ `laravel-rust 0.3`).

## Unreleased

- Add the `crud` feature: `CancerberoPermissions<U>`, a `csgt_crud::Permissions` that answers from the user's roles (god role: everything) ([ADR 0008](docs/decisions/0008-crud-permissions-bridge.md)). Depends on `csgt-crud` (git, `main`) and `async-trait`.
- Add the default feature `mysql` (`laravel-rust/database-mysql`) so the crate builds on its own; apps on another driver use `default-features = false`. CI now runs `cargo build` and `cargo build --features menu`.
- The optional `csgt-menu` dependency (feature `menu`) is now a git dependency on `softlogic-gt/menu-rust` (`main`) instead of a path dependency; in the meta workspace a `[patch]` points it at the local checkout.
- Repository created from the csgt package template.
- Add the migrations (one per table, final 8.x shape, `users.active`) and the models `Role`, `RoleModulePermission`, `UserRole`, `Module`, `Permission`, `ModulePermission` ([ADR 0003](docs/decisions/0003-schema-strategy.md)).
- Add `Cancerbero<U>`: `can`, `crud_permissions`, `is_god`, `god_role`, and the route middleware that requires the permission named by the handler path, with `requires` and `RoutePermission::permission` to declare it ([ADR 0002](docs/decisions/0002-permission-names-from-handlers.md)).
- Add `CancerberoConfig` (`CANCERBERO_GOD_ROLE`, `CANCERBERO_HANDLER_PREFIX`).
- Parity cases `schema-final`, `permission-checks`, `middleware-401`; `parity/run.sh` now starts a throwaway MySQL.
- Add `Section`, `Permissions`, `MenuPermission` and the lists `ALL`, `INDEX`, `REPORT` (`CsgtModule`), and `models::Menu`.
- Add `seed::{all, modules, permissions, module_permissions, menus, god}` for the `csgt/ui` seeders, and `invalidate_menus` instead of `Cache::flush()` ([ADR 0004](docs/decisions/0004-seeding-api.md), [ADR 0005](docs/decisions/0005-menu-cache-versioning.md)). `InitialSeeder` is not ported.
- Add the `menu` feature: `menu::menu_for_role`, `menu::nodes`, `Cancerbero::menu_nodes`, with a per-user versioned cache.
- Add the `csgt:adopt` command and `adopt::schema_differences` ([ADR 0006](docs/decisions/0006-adopt.md)).
- Parity cases `seeders` and `role-menu`, with the unmodified PHP seeders and `Menu.php` in `parity/upstream/`. `docs/upstream-requests.md`.
- Add the initial god user: `csgt:god --init/--rotate`, `seed::god_user`, `GodConfig`, `god::{init_env, is_active}` ([ADR 0007](docs/decisions/0007-god-user.md)). Replaces `InitialSeeder`. Default login `sl@<slug of APP_NAME>.com.gt`; roles 1 and 2 are only created when missing.
