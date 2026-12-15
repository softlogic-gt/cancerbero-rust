//! `csgt:adopt`: puts a database that `csgt/cancerbero` 8.x built under the Rust migrations.
//!
//! The Rust migrations create the tables again, which fails on such a database. `csgt:adopt` checks
//! that the tables are what the PHP migrations leave, then records the package's migrations as
//! run, in one new batch, so `migrate` skips them ([ADR 0004](../docs/decisions/0006-adopt.md)).

use laravel::console::{Console, command};
use laravel::db;
use serde_json::{Map, Value, json};

/// The package's migrations, in the order they run.
pub const MIGRATION_NAMES: &[&str] = include!(concat!(env!("OUT_DIR"), "/migration_names.rs"));

/// The tables after every PHP migration, recorded by `parity/cases/schema-final.php`.
const EXPECTED: &str = include_str!("../parity/fixtures/schema-final.json");

/// The tables the package owns, then the `users` table, of which only `active` is the package's.
const TABLES: [&str; 10] = [
    "modules",
    "permissions",
    "module_permissions",
    "roles",
    "role_module_permissions",
    "user_roles",
    "password_histories",
    "menus",
    "users",
    "migrations",
];

/// Record the migrations of csgt-cancerbero as run on a database that PHP built.
///
/// Refuses, and prints what differs, unless every table has the shape the PHP migrations leave.
#[command("csgt:adopt")]
pub async fn adopt(console: &mut Console) -> laravel::Result<u8> {
    let recorded = recorded().await?;
    let pending: Vec<&str> = MIGRATION_NAMES
        .iter()
        .copied()
        .filter(|name| !recorded.iter().any(|recorded| recorded == name))
        .collect();

    if pending.is_empty() {
        console.info("The migrations of csgt-cancerbero are already recorded. Nothing to do.");

        return Ok(0);
    }

    let differences = schema_differences().await?;
    if !differences.is_empty() {
        console.error("The database is not the one `csgt/cancerbero` 8.x leaves:");
        for difference in &differences {
            console.error(format!("  {difference}"));
        }
        console.error("Nothing was recorded.");

        return Ok(1);
    }

    let batch = db::query!("SELECT COALESCE(MAX(batch), 0) + 1 AS next FROM migrations")
        .select_one()
        .await?
        .map_or(Ok(1), |row| row.try_get::<i64>("next"))?;
    let rows: Vec<_> = pending
        .iter()
        .map(|name| db::values! { migration: *name, batch: batch })
        .collect();
    db::table("migrations").insert(rows).await?;

    console.success(format!("Recorded {} migrations in batch {batch}.", pending.len()));

    Ok(0)
}

/// The names in the ledger, or none when there is no ledger table.
async fn recorded() -> laravel::Result<Vec<String>> {
    if !db::default_connection()?.schema().has_table("migrations").await? {
        return Ok(Vec::new());
    }

    db::query!("SELECT migration FROM migrations")
        .select()
        .await?
        .iter()
        .map(|row| row.try_get("migration"))
        .collect()
}

/// What differs between the database and the tables PHP leaves, one line each; empty when it is the same.
///
/// A table's columns, indexes and foreign keys are compared by name. `timestamp` and `datetime(6)`
/// count as the same type ([ADR 0003](../docs/decisions/0003-schema-strategy.md)).
///
/// # Errors
///
/// Fails when the database can't be queried.
pub async fn schema_differences() -> laravel::Result<Vec<String>> {
    let expected: Value = serde_json::from_str(EXPECTED)?;
    let mut differences = Vec::new();

    for table in TABLES {
        let mut wanted = expected["output"][table].clone();
        let mut live = describe(table).await?;

        if live["columns"].as_array().is_some_and(Vec::is_empty) {
            differences.push(format!("{table}: the table is missing"));
            continue;
        }

        for column in wanted["columns"].as_array_mut().into_iter().flatten() {
            column.as_object_mut().map(|column| column.remove("collation"));
        }
        for column in live["columns"].as_array_mut().into_iter().flatten() {
            if column["type"] == "datetime(6)" {
                column["type"] = json!("timestamp");
            }
        }
        if table == "users" {
            keep_only_the_active_column(&mut wanted);
            keep_only_the_active_column(&mut live);
        }

        for kind in ["columns", "indexes", "foreign_keys"] {
            differences.extend(compare(table, kind, &wanted[kind], &live[kind]));
        }
    }

    Ok(differences)
}

fn keep_only_the_active_column(table: &mut Value) {
    table["columns"]
        .as_array_mut()
        .into_iter()
        .for_each(|columns| columns.retain(|column| column["name"] == "active"));
    table["indexes"] = json!([]);
    table["foreign_keys"] = json!([]);
}

/// Compares the entries of a table's `columns`, `indexes` or `foreign_keys` by name.
fn compare(table: &str, kind: &str, wanted: &Value, live: &Value) -> Vec<String> {
    let label = match kind {
        "columns" => "column",
        "indexes" => "index",
        _ => "foreign key",
    };
    let by_name = |entries: &Value| -> Map<String, Value> {
        entries
            .as_array()
            .into_iter()
            .flatten()
            .map(|entry| (entry["name"].as_str().unwrap_or_default().to_owned(), entry.clone()))
            .collect()
    };
    let (wanted, live) = (by_name(wanted), by_name(live));
    let mut differences = Vec::new();

    for (name, entry) in &wanted {
        match live.get(name) {
            None => differences.push(format!("{table}: {label} `{name}` is missing")),
            Some(found) if found != entry => {
                differences.push(format!("{table}: {label} `{name}` is {found} but PHP has {entry}"));
            }
            Some(_) => {}
        }
    }
    for name in live.keys().filter(|name| !wanted.contains_key(*name)) {
        differences.push(format!("{table}: {label} `{name}` is not expected"));
    }

    differences
}

/// A table's columns, indexes and foreign keys, in the shape `parity/lib.php` records them.
///
/// # Errors
///
/// Fails when the database can't be queried.
pub async fn describe(table: &str) -> laravel::Result<Value> {
    let columns = db::query!(
        "SELECT CAST(column_name AS CHAR) AS name, CAST(column_type AS CHAR) AS type, CAST(is_nullable AS CHAR) AS nullable,
                CAST(column_default AS CHAR) AS dflt, CAST(extra AS CHAR) AS extra
         FROM information_schema.columns WHERE table_schema = DATABASE() AND table_name = {table} ORDER BY ordinal_position"
    )
    .select()
    .await?;
    let indexes = db::query!(
        "SELECT CAST(index_name AS CHAR) AS name, non_unique AS not_unique, CAST(GROUP_CONCAT(column_name ORDER BY seq_in_index) AS CHAR) AS cols
         FROM information_schema.statistics WHERE table_schema = DATABASE() AND table_name = {table}
         GROUP BY index_name, non_unique ORDER BY index_name"
    )
    .select()
    .await?;
    let foreign_keys = db::query!(
        "SELECT CAST(k.constraint_name AS CHAR) AS name, CAST(GROUP_CONCAT(k.column_name ORDER BY k.ordinal_position) AS CHAR) AS cols,
                CAST(k.referenced_table_name AS CHAR) AS ref_table,
                CAST(GROUP_CONCAT(k.referenced_column_name ORDER BY k.ordinal_position) AS CHAR) AS ref_cols,
                CAST(r.update_rule AS CHAR) AS on_update, CAST(r.delete_rule AS CHAR) AS on_delete
         FROM information_schema.key_column_usage k
         JOIN information_schema.referential_constraints r
           ON r.constraint_schema = k.constraint_schema AND r.constraint_name = k.constraint_name
         WHERE k.table_schema = DATABASE() AND k.table_name = {table} AND k.referenced_table_name IS NOT NULL
         GROUP BY k.constraint_name, k.referenced_table_name, r.update_rule, r.delete_rule ORDER BY k.constraint_name"
    )
    .select()
    .await?;

    let list = |value: String| value.split(',').map(str::to_owned).collect::<Vec<_>>();

    Ok(json!({
        "columns": columns.iter().map(|row| Ok(json!({
            "name": row.try_get::<String>("name")?,
            "type": row.try_get::<String>("type")?,
            "nullable": row.try_get::<String>("nullable")? == "YES",
            "default": row.try_get::<Option<String>>("dflt")?,
            "extra": row.try_get::<String>("extra")?,
        }))).collect::<laravel::Result<Vec<_>>>()?,
        "indexes": indexes.iter().map(|row| Ok(json!({
            "name": row.try_get::<String>("name")?,
            "unique": row.try_get::<i64>("not_unique")? == 0,
            "columns": list(row.try_get::<String>("cols")?),
        }))).collect::<laravel::Result<Vec<_>>>()?,
        "foreign_keys": foreign_keys.iter().map(|row| Ok(json!({
            "name": row.try_get::<String>("name")?,
            "columns": list(row.try_get::<String>("cols")?),
            "references": format!("{}({})", row.try_get::<String>("ref_table")?, row.try_get::<String>("ref_cols")?),
            "on_update": row.try_get::<String>("on_update")?,
            "on_delete": row.try_get::<String>("on_delete")?,
        }))).collect::<laravel::Result<Vec<_>>>()?,
    }))
}
