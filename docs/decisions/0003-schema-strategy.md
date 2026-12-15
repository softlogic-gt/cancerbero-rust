# 0003. One forward migration per table, in the final 8.x shape

- Status: accepted
- Date: 2026-12-15

## Context

`csgt/cancerbero` 8.x ships ten migrations, the last of which (`2021_06_17_085200_add_names_to_cancerbero`) rewrites half of them: it drops the numeric ids of `modules`, `permissions` and `module_permissions`, keys them by `name`, replaces the join ids by names in `role_module_permissions`, and reshapes `menus`. `laravel-rust` migrations only run forward and one table per file is safest on MySQL, where DDL commits implicitly (`docs/migrations.md`).

## Decision

- Nine migrations, `2014_12_15_000001` to `000009`, each creating one table in its final shape (`users.active` is an `alter`). Their names differ from the PHP file names on purpose: they are a different set of changes.
- The shape is whatever the PHP migrations leave behind. `parity/cases/schema-final.php` runs them on MySQL 8.4 and records columns, types, nullability, defaults, keys and foreign keys from `information_schema` (plus `SHOW CREATE TABLE` for reading). `tests/schema.rs` compares the Rust migrations with that fixture, column by column.
- The database must be MySQL: the fixture is MySQL's and the package targets MySQL (D11).
- `menus` is created here because the `add_names` migration reshapes it; `csgt-menu` has no tables.
- `password_histories` and `users.active` are created although nothing in 3a uses them: PHP created them.

## Known differences from a PHP-built database

| Difference | Why | Effect |
|---|---|---|
| `created_at`/`updated_at` are `datetime(6)`, PHP has `timestamp` | The schema builder writes every timestamp as `datetime(6)` on MySQL (`docs/schema.md`, column types). | Fresh databases differ from PHP ones in these columns only. The models read both (`tests/models.rs`, `roles_read_the_timestamp_columns_php_created`). The test expects `datetime(6)` where the fixture says `timestamp`. |
| Collation | PHP's connection forced `utf8mb4_unicode_ci`; the server default is used here. | Not compared. |

## The migration ledger and `csgt:adopt`

`laravel-rust` records migrations in a table named `migrations` with `id int unsigned auto_increment`, `migration varchar(255)`, `batch int` (`Migrator::create_table`, `laravel-rust-database/src/db/migrations.rs`). Laravel PHP's table has the same name and the same three columns with the same types; `tests/schema.rs::the_migrations_table_has_the_shape_php_uses` checks the Rust-created table against the PHP one. So **they collide by design: the two share one ledger**:

- On an existing PHP database `migrate` finds the table, reads the PHP rows, takes `max(batch) + 1` for its own, and runs every Rust migration whose name is not recorded. The names differ from PHP's, so it would try to `CREATE TABLE modules` again and fail.
- `migrate:status` lists the PHP rows as `ran, not registered`. That is harmless.
- PHP's `migrate` on the same database ignores the Rust rows, so the two can coexist.

`csgt:adopt` (D9) can therefore be a plain insert into `migrations` of the Rust names, in one new batch, after checking that the database matches the fixture (the same comparison as `tests/schema.rs`). It must refuse when a table is missing or differs. An alternative is to make each migration skip when `has_table` is true; adopt would still be needed for `users.active`. `csgt:adopt` is built in 3b as described, without `has_table` skips in the migrations ([ADR 0006](0006-adopt.md)).

The `datetime(6)` against `timestamp` difference is accepted on purpose (it also avoids the 2038 limit of `timestamp`): `csgt:adopt` and `tests/schema.rs` normalise it, and an adopted PHP database keeps its `timestamp` columns.
