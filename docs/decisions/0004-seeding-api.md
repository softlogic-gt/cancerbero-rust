# 0004. Seeding is a set of functions over a constant list of sections

- Status: accepted
- Date: 2026-12-15

## Context

`csgt/ui` generates seven seeder classes into the application (`upstream/ui/src/Auth/stubs/seeders/`). Five of them read the application's `Sections.php`, a collection of `CsgtModule` objects, and write `modules`, `permissions`, `module_permissions` and `menus`; `GodSeeder` grants every module permission to role 1. `DatabaseSeeder` runs four of them and then calls `Cache::flush()`. `InitialSeeder` creates a god user with a fixed password.

`laravel-rust` seeders are functions annotated `#[seeder]` that take no parameters (`docs/seeding.md`), so the package cannot register a seeder that knows the application's sections.

## Decision

- `Section` (`CsgtModule`) is plain data built with `const fn`s, so an application writes `pub const SECTIONS: &[Section] = &[...]`. `Permissions` is `All`, `Index`, `Report`, `Custom(&[..])` or `None`, and `ALL`, `INDEX` and `REPORT` are PHP's lists. `MenuPermission` is `Permission("index")` (the default) or `None` (PHP's `0`).
- `csgt_cancerbero::seed` has one function per PHP seeder (`modules`, `permissions`, `module_permissions`, `menus`, `god`) and `all` for `DatabaseSeeder`. The application calls them from its own `#[seeder]` functions.
- The tables are replaced, not merged: `TRUNCATE` and insert, as in PHP. No table that is truncated is the target of a foreign key.
- `seed::all` ends with `invalidate_menus()` instead of `Cache::flush()`. PHP's flush empties the whole store, sessions and other applications' entries included on a shared store ([ADR 0005](0005-menu-cache-versioning.md)).
- `seed::god` uses `CANCERBERO_GOD_ROLE` where PHP hard-codes role 1 (same default). It adds the missing grants and then removes the ones that name no module permission, instead of deleting and inserting all of them. The result is the same table; grants that stay keep their row. It does not turn foreign key checks off, so a missing role is an error rather than orphan rows. It is not a transaction because `seed::all` truncates, MySQL commits on `TRUNCATE`, and the `laravel-rust` test transaction does not survive that.
- A permission given as a number (PHP indexes into something it never defines) has no counterpart.
- **`InitialSeeder` is replaced**, not ported: it seeded a fixed god user whose password hash was in the stub. See [ADR 0007](0007-god-user.md).

## Consequences

- `parity/cases/seeders.php` runs the unmodified PHP seeders (copied to `parity/upstream/`) against a sample `Sections`; `tests/seeding.rs` runs the Rust ones against the same sections and compares the tables, apart from timestamps (`*_set`) and the ids of `role_module_permissions`.
- Sections written in Rust are checked at compile time; a typo in a permission list is a Rust string the compiler cannot see, as in PHP.
