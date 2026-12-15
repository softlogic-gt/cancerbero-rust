# 0006. `csgt:adopt` records the migrations after checking the schema

- Status: accepted
- Date: 2026-12-15

## Context

[ADR 0003](0003-schema-strategy.md): the Rust migrations share the `migrations` ledger with PHP's and create tables that a PHP application already has. On such a database `migrate` would fail at `CREATE TABLE modules`. D9 asks for a command that marks the Rust migrations as run on existing databases.

## Decision

- `csgt:adopt` (a `#[command]`, found through `app.discover`) inserts the nine migration names of the package into `migrations` in one new batch (`max(batch) + 1`), once the live schema matches `parity/fixtures/schema-final.json`, which is embedded in the crate. The comparison is the one of `tests/schema.rs`: columns, indexes and foreign keys of every table, by name, with `timestamp` and `datetime(6)` taken as one type. Of `users` only the `active` column is compared; the rest of the table is the application's.
- If anything differs (missing table, different or extra column, missing index or foreign key) it records nothing, prints each difference and exits with `1`. There is no `--force`.
- If every name is already recorded it says so and exits `0` without looking at the schema.
- The names come from `database/migrations` at build time (`build.rs`), because `laravel-rust` keeps the registered names private. `tests/adopt.rs` checks that they are the names `migrate` records.
- Migrations stay plain: no `has_table` skips, which would hide drift.

## Consequences

- An application that was changed by hand (an extra column on `roles`, a renamed index) has to be brought to the PHP shape first, or the Rust models and this check will disagree with its database anyway.
- The application's own migrations (its `users` table) are its business: adopt does not record them.
- Tests build the PHP database from the `SHOW CREATE TABLE` text in the fixture, so they do not need PHP.
