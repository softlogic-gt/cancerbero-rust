//! The initial god user: the replacement of PHP's `InitialSeeder` ([ADR 0007](../docs/decisions/0007-god-user.md)).
//!
//! `csgt:god --init` writes `CSGT_GOD_ENABLED`, `CSGT_GOD_EMAIL` and a random `CSGT_GOD_PASSWORD`
//! into `.env`; [`seed::god_user`](crate::seed::god_user) creates the user from them. The plain
//! password is never printed or logged.

use std::path::Path;
use std::{fs, io};

use laravel::console::{Console, command};
use laravel::db;

use crate::config::{default_email, project_slug};

const PASSWORD: &str = "CSGT_GOD_PASSWORD";
const ENABLED: &str = "CSGT_GOD_ENABLED";
const EMAIL: &str = "CSGT_GOD_EMAIL";

/// What [`init_env`] did to the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvChange {
    /// A password was generated and written.
    Written,
    /// There already was a password and it was left alone.
    Kept,
}

/// Sets the god variables in the `.env` file at `path`, leaving every other line as it was.
///
/// Without a non-empty `CSGT_GOD_PASSWORD` (or with `rotate`) it generates a 32-character
/// password from the operating system's random source and writes it. `CSGT_GOD_ENABLED=true`
/// and `CSGT_GOD_EMAIL=sl@<project>.com.gt` are added when absent and never changed. A line that is
/// there keeps its place; new ones go at the end.
///
/// # Errors
///
/// Fails when the file can't be read (a missing file counts as empty) or written.
pub fn init_env(path: &Path, project: &str, rotate: bool) -> io::Result<EnvChange> {
    let current = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };

    if !rotate && get(&current, PASSWORD).is_some_and(|password| !password.is_empty()) {
        return Ok(EnvChange::Kept);
    }

    let mut text = current;
    for (key, default) in [(ENABLED, "true".to_owned()), (EMAIL, default_email(project))] {
        if get(&text, key).is_none() {
            text = set(&text, key, &default);
        }
    }
    text = set(&text, PASSWORD, &laravel::str::random(32));
    fs::write(path, text)?;

    Ok(EnvChange::Written)
}

fn get<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
}

/// Replaces the first `key=` line, or appends one.
fn set(text: &str, key: &str, value: &str) -> String {
    let mut done = false;
    let mut out = String::with_capacity(text.len() + key.len() + value.len() + 2);

    for line in text.split_inclusive('\n') {
        if !done && line.strip_prefix(key).is_some_and(|rest| rest.starts_with('=')) {
            out.push_str(&format!("{key}={value}"));
            out.push_str(&line[line.trim_end_matches(['\n', '\r']).len()..]);
            done = true;
        } else {
            out.push_str(line);
        }
    }
    if !done {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&format!("{key}={value}\n"));
    }

    out
}

/// Whether the user exists and is active (`users.active`). Login must reject the others, which
/// is how `CSGT_GOD_ENABLED=false` shuts the god user out.
///
/// # Errors
///
/// Fails when the database can't be queried.
pub async fn is_active(user_id: u64) -> laravel::Result<bool> {
    let row = db::query!("SELECT active FROM users WHERE id = {user_id}")
        .select_one()
        .await?;

    row.map_or(Ok(false), |row| row.try_get("active"))
}

/// Set up the initial god user's login in `.env`.
///
/// `--init` writes `CSGT_GOD_ENABLED`, `CSGT_GOD_EMAIL` and a random `CSGT_GOD_PASSWORD` unless a
/// password is already there. `--rotate` replaces the password. The password is not printed.
#[command("csgt:god")]
pub async fn god(
    /// Generate the password if `.env` has none.
    #[arg(long)]
    init: bool,
    /// Replace the password even if `.env` has one.
    #[arg(long)]
    rotate: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    if !init && !rotate {
        console.error("Pass --init to set up the god user in .env, or --rotate to replace its password.");

        return Ok(1);
    }

    let app = &laravel::config().app;
    let path = app.base_path.join(".env");

    match init_env(&path, &project_slug(&app.name), rotate)? {
        EnvChange::Written => console.success(format!(
            "Wrote {PASSWORD} (and the other CSGT_GOD_* variables when missing) to {}. Run the god seeder to apply it.",
            path.display()
        )),
        EnvChange::Kept => console.info(format!(
            "{PASSWORD} is already set in {}. Use --rotate to replace it.",
            path.display()
        )),
    }

    Ok(0)
}
