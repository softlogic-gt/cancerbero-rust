# 0005. Menus are cached per user under a version that invalidation bumps

- Status: accepted
- Date: 2026-12-15

## Context

PHP caches each user's menu with `rememberForever('menu-collection-v2-<id>')` and clears it with `Cache::flush()` in the seeders; after editing roles an application had to flush the store too. The `laravel-rust` cache has no `forever`: every entry takes a lifetime (`cache::put`, `cache::remember`), and it cannot delete by prefix. `cache::flush` empties the store.

## Decision

- The menu of user `42` is cached under `csgt-cancerbero:menu:<version>:42` for 365 days. `<version>` is the integer under `csgt-cancerbero:menu-version`, 0 when absent.
- `invalidate_menus()` increments the version (`cache::increment_or_add`). Entries under older versions are never read again and expire by themselves. Nothing else in the store is touched.
- What is cached is the rows `menu_for_role` returns, not the tree: the active entry depends on the request.
- The seeders call `invalidate_menus()`. Applications call it after anything that changes what a menu shows: `roles`, `user_roles`, `role_module_permissions`, `menus`. The package edits none of them outside the seeders (roles are edited in the `csgt-utils` admin screens, phase 6, which will call it).
- `invalidate_menus` does not need the `menu` feature, because the seeders do not.
- The `memory` cache store is per process: a seeder run from the command line cannot reach a running server. Production should use `database` or `redis`; with `memory`, restart the server.
- Menu errors: `csgt_menu::MenuError` (a route that is its own ancestor) is logged with `tracing::error!` and the menu comes out empty, so a bad row never answers a page with `500`. The cached rows are not at fault, so the error is not cached.

## Consequences

- No flush of the whole store, and no key list to maintain.
- A version key that expires (a year without invalidation) restarts at 0; entries of version 0 written in that time are as old as the key, so they expire with it. Not worth guarding.
- Wanted from the framework: a `forever` and prefix deletion ([upstream-requests.md](../upstream-requests.md)).
