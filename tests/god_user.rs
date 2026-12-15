mod common;

use std::sync::OnceLock;

use csgt_cancerbero::god::is_active;
use csgt_cancerbero::seed;
use laravel::db;
use laravel::hash;
use laravel::testing::prelude::*;

/// The password of the test god user, made up for this run.
fn password() -> &'static str {
    static PASSWORD: OnceLock<String> = OnceLock::new();
    PASSWORD.get_or_init(|| laravel::str::random(24))
}

fn app_with(enabled: &str, password: Option<&str>) -> Application {
    let mut app = common::configure()
        .with_env("APP_NAME", "My Test App")
        .with_env("CSGT_GOD_ENABLED", enabled);
    if let Some(password) = password {
        app = app.with_env("CSGT_GOD_PASSWORD", password);
    }

    app.create()
}

fn enabled() -> Application {
    app_with("true", Some(password()))
}
fn disabled() -> Application {
    app_with("false", Some(password()))
}
fn without_password() -> Application {
    app_with("true", None)
}
fn short_password() -> Application {
    app_with("true", Some("short"))
}
fn custom_email() -> Application {
    common::configure()
        .with_env("CSGT_GOD_PASSWORD", password())
        .with_env("CSGT_GOD_EMAIL", "root@example.com")
        .create()
}

struct GodRow {
    id: u64,
    name: String,
    password: String,
    active: bool,
}

async fn god_row(email: &str) -> laravel::Result<Option<GodRow>> {
    let row = db::query!("SELECT id, name, password, active FROM users WHERE email = {email}")
        .select_one()
        .await?;

    row.map(|row| {
        Ok(GodRow {
            id: row.try_get::<u64>("id")?,
            name: row.try_get("name")?,
            password: row.try_get("password")?,
            active: row.try_get("active")?,
        })
    })
    .transpose()
}

async fn count(table: &str) -> laravel::Result<i64> {
    Ok(db::table(table).count().await?.try_into().expect("a small count"))
}

#[laravel::test(app = enabled)]
async fn seeding_creates_the_roles_the_user_and_the_grants(_app: Application) -> laravel::Result<()> {
    seed::all(common::SAMPLE_SECTIONS).await?;

    seed::god_user().await?;

    let roles = db::query!("SELECT id, name, description FROM roles ORDER BY id")
        .select()
        .await?;
    assert_eq!(roles.len(), 2);
    assert_eq!(roles[0].try_get::<String>("name")?, "Backdoor");
    assert_eq!(roles[0].try_get::<String>("description")?, "Rol Backdoor");
    assert_eq!(roles[1].try_get::<String>("name")?, "User");
    assert_eq!(roles[1].try_get::<String>("description")?, "Default end user role");

    let god = god_row("sl@my-test-app.com.gt").await?.expect("the god user");
    assert_eq!(god.name, "My Test App");
    assert!(god.active);
    assert!(hash::check(password(), &god.password).await);
    assert_ne!(god.password, password());

    let user_id = god.id;
    let assigned = db::query!("SELECT role_id FROM user_roles WHERE user_id = {user_id}")
        .select()
        .await?;
    assert_eq!(assigned.len(), 1);
    assert_eq!(assigned[0].try_get::<i64>("role_id")?, 1);
    assert_eq!(count("role_module_permissions").await?, 23);
    assert!(is_active(god.id).await?);

    Ok(())
}

#[laravel::test(app = enabled)]
async fn seeding_again_changes_nothing(_app: Application) -> laravel::Result<()> {
    seed::all(common::SAMPLE_SECTIONS).await?;
    seed::god_user().await?;
    let first = god_row("sl@my-test-app.com.gt").await?.expect("the god user");

    seed::god_user().await?;

    let second = god_row("sl@my-test-app.com.gt").await?.expect("the god user");
    assert_eq!(second.id, first.id);
    assert_eq!(
        second.password, first.password,
        "a matching password is not hashed again"
    );
    assert_eq!(count("users").await?, 1);
    assert_eq!(count("user_roles").await?, 1);
    assert_eq!(count("roles").await?, 2);
    assert_eq!(count("role_module_permissions").await?, 23);

    Ok(())
}

#[laravel::test(app = enabled)]
async fn a_changed_password_in_env_is_hashed_again(_app: Application) -> laravel::Result<()> {
    seed::all(common::SAMPLE_SECTIONS).await?;
    seed::god_user().await?;
    let old = hash::make("an-older-password-123456").await?;
    let old = old.as_str();
    db::query!("UPDATE users SET password = {old} WHERE email = 'sl@my-test-app.com.gt'")
        .update()
        .await?;

    seed::god_user().await?;

    let god = god_row("sl@my-test-app.com.gt").await?.expect("the god user");
    assert!(hash::check(password(), &god.password).await);
    assert!(!hash::check("an-older-password-123456", &god.password).await);

    Ok(())
}

#[laravel::test(app = disabled)]
async fn disabled_means_the_user_is_inactive(_app: Application) -> laravel::Result<()> {
    seed::all(common::SAMPLE_SECTIONS).await?;
    seed::god_user().await?;

    let god = god_row("sl@my-test-app.com.gt").await?.expect("the god user");
    assert!(!god.active);
    assert!(!is_active(god.id).await?);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_default_is_enabled_and_a_missing_user_is_not_active(_app: Application) -> laravel::Result<()> {
    assert!(!is_active(999).await?);

    Ok(())
}

#[laravel::test(app = without_password)]
async fn enabled_without_a_password_is_an_error(_app: Application) -> laravel::Result<()> {
    seed::all(common::SAMPLE_SECTIONS).await?;

    let error = seed::god_user().await.expect_err("refuses");

    assert!(format!("{error:?}").contains("CSGT_GOD_PASSWORD"));
    assert_eq!(count("users").await?, 0);

    Ok(())
}

#[laravel::test(app = short_password)]
async fn a_password_under_16_characters_is_an_error_that_does_not_repeat_it(_app: Application) -> laravel::Result<()> {
    seed::all(common::SAMPLE_SECTIONS).await?;

    let error = format!("{:?}", seed::god_user().await.expect_err("refuses"));

    assert!(error.contains("16"));
    assert!(!error.contains("short"));

    Ok(())
}

#[laravel::test(app = custom_email)]
async fn the_email_can_be_set(_app: Application) -> laravel::Result<()> {
    seed::all(common::SAMPLE_SECTIONS).await?;

    seed::god_user().await?;

    assert!(god_row("root@example.com").await?.is_some());

    Ok(())
}

#[test]
fn the_config_never_shows_the_password() {
    use csgt_cancerbero::GodConfig;

    let config = GodConfig {
        enabled: true,
        email: None,
        password: Some("super-secret-password-1234".to_owned()),
    };

    assert!(!format!("{config:?}").contains("super-secret"));
}

#[laravel::test(app = enabled)]
async fn roles_an_application_renamed_keep_their_names(_app: Application) -> laravel::Result<()> {
    seed::all(common::SAMPLE_SECTIONS).await?;
    seed::god_user().await?;
    db::query!("UPDATE roles SET name = 'Root', description = 'Our root' WHERE id = 1")
        .update()
        .await?;

    seed::god_user().await?;

    let role = db::query!("SELECT name, description FROM roles WHERE id = 1")
        .select_one()
        .await?
        .expect("role 1");
    assert_eq!(role.try_get::<String>("name")?, "Root");
    assert_eq!(role.try_get::<String>("description")?, "Our root");

    Ok(())
}
