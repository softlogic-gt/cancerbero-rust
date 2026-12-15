mod common;

use std::fs;
use std::path::PathBuf;

use laravel::testing::prelude::*;

fn base_path() -> PathBuf {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("csgt-god-cmd-{}", laravel::str::random(12)));
        fs::create_dir_all(&dir).expect("a temp dir");
        dir
    })
    .clone()
}

fn create() -> Application {
    common::configure()
        .with_env("APP_BASE_PATH", base_path().to_str().expect("utf-8"))
        .with_env("APP_NAME", "Command App")
        .create()
}

fn password_in_env_file() -> String {
    fs::read_to_string(base_path().join(".env"))
        .expect("the .env")
        .lines()
        .find_map(|line| line.strip_prefix("CSGT_GOD_PASSWORD=").map(str::to_owned))
        .expect("a password")
}

// One test, because the commands share the directory.
#[laravel::test(app = create)]
async fn init_writes_the_env_file_and_never_prints_the_password(app: Application) -> laravel::Result<()> {
    fs::write(base_path().join(".env"), "APP_NAME=\"Command App\"\n")?;

    app.command("csgt:god --init")
        .await
        .assert_successful()
        .assert_error_output_contains("CSGT_GOD_PASSWORD")
        .assert_error_output_contains(".env");
    let first = password_in_env_file();
    let env = fs::read_to_string(base_path().join(".env"))?;
    assert!(env.contains("CSGT_GOD_EMAIL=sl@command-app.com.gt\n"));

    app.command("csgt:god --init")
        .await
        .assert_successful()
        .assert_error_output_missing(&first)
        .assert_output_missing(&first);
    assert_eq!(password_in_env_file(), first, "kept without --rotate");

    let rotated = app.command("csgt:god --rotate").await;
    let second = password_in_env_file();
    assert_ne!(second, first);
    rotated
        .assert_successful()
        .assert_error_output_missing(&second)
        .assert_output_missing(&second);

    Ok(())
}
