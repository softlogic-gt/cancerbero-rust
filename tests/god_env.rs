use std::fs;
use std::path::PathBuf;

use csgt_cancerbero::god::{EnvChange, init_env};

/// A `.env` in a fresh temporary directory.
fn env_file(contents: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("csgt-god-{}", laravel::str::random(12)));
    fs::create_dir_all(&dir).expect("a temp dir");
    let path = dir.join(".env");
    fs::write(&path, contents).expect("a .env");

    path
}

fn value(contents: &str, key: &str) -> Option<String> {
    contents
        .lines()
        .find_map(|line| line.strip_prefix(&format!("{key}=")))
        .map(str::to_owned)
}

const OTHER_LINES: &str = "APP_NAME=\"My App\"\n# a comment\n\nDB_HOST=127.0.0.1\nAPP_KEY=base64:abc==\n";

#[test]
fn init_writes_the_three_variables_and_leaves_the_other_lines_alone() {
    let path = env_file(OTHER_LINES);

    let change = init_env(&path, "my-app", false).expect("writes");

    assert_eq!(change, EnvChange::Written);
    let after = fs::read_to_string(&path).unwrap();
    assert!(
        after.starts_with(OTHER_LINES),
        "the lines that were there stay byte for byte"
    );
    assert_eq!(value(&after, "CSGT_GOD_ENABLED").as_deref(), Some("true"));
    assert_eq!(value(&after, "CSGT_GOD_EMAIL").as_deref(), Some("sl@my-app.com.gt"));
    assert!(value(&after, "CSGT_GOD_PASSWORD").is_some());
}

#[test]
fn a_file_without_a_final_newline_gets_one_before_the_new_lines() {
    let path = env_file("APP_KEY=x");

    init_env(&path, "my-app", false).unwrap();

    let after = fs::read_to_string(&path).unwrap();
    assert!(after.starts_with("APP_KEY=x\nCSGT_GOD_ENABLED="));
}

#[test]
fn the_password_is_long_url_safe_and_random() {
    let first = env_file("");
    let second = env_file("");
    init_env(&first, "a", false).unwrap();
    init_env(&second, "a", false).unwrap();

    let password = |path: &PathBuf| value(&fs::read_to_string(path).unwrap(), "CSGT_GOD_PASSWORD").unwrap();

    assert!(password(&first).len() >= 24);
    assert!(
        password(&first)
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    );
    assert_ne!(password(&first), password(&second));
}

#[test]
fn an_existing_password_is_kept_without_rotate() {
    let path = env_file("CSGT_GOD_PASSWORD=already-here-1234567890\nCSGT_GOD_EMAIL=me@x\n");
    let before = fs::read_to_string(&path).unwrap();

    let change = init_env(&path, "my-app", false).unwrap();

    assert_eq!(change, EnvChange::Kept);
    assert_eq!(fs::read_to_string(&path).unwrap(), before);
}

#[test]
fn rotate_replaces_only_the_password() {
    let path =
        env_file("A=1\nCSGT_GOD_PASSWORD=already-here-1234567890\nCSGT_GOD_EMAIL=me@x\nCSGT_GOD_ENABLED=false\nB=2\n");

    let change = init_env(&path, "my-app", true).unwrap();

    assert_eq!(change, EnvChange::Written);
    let after = fs::read_to_string(&path).unwrap();
    assert_ne!(
        value(&after, "CSGT_GOD_PASSWORD").as_deref(),
        Some("already-here-1234567890")
    );
    assert_eq!(value(&after, "CSGT_GOD_EMAIL").as_deref(), Some("me@x"));
    assert_eq!(value(&after, "CSGT_GOD_ENABLED").as_deref(), Some("false"));
    assert!(after.starts_with("A=1\nCSGT_GOD_PASSWORD="), "the line keeps its place");
    assert!(after.ends_with("CSGT_GOD_ENABLED=false\nB=2\n"));
}

#[test]
fn an_empty_password_counts_as_missing_and_the_other_two_stay() {
    let path = env_file("CSGT_GOD_PASSWORD=\nCSGT_GOD_EMAIL=me@x\n");

    let change = init_env(&path, "my-app", false).unwrap();

    assert_eq!(change, EnvChange::Written);
    let after = fs::read_to_string(&path).unwrap();
    assert!(value(&after, "CSGT_GOD_PASSWORD").unwrap().len() >= 24);
    assert_eq!(value(&after, "CSGT_GOD_EMAIL").as_deref(), Some("me@x"));
    assert_eq!(value(&after, "CSGT_GOD_ENABLED").as_deref(), Some("true"));
    assert_eq!(after.matches("CSGT_GOD_EMAIL").count(), 1);
}

#[test]
fn a_missing_file_is_created() {
    let path = env_file("");
    fs::remove_file(&path).unwrap();

    init_env(&path, "my-app", false).unwrap();

    assert!(value(&fs::read_to_string(&path).unwrap(), "CSGT_GOD_PASSWORD").is_some());
}
