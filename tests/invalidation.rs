mod common;

use csgt_cancerbero::{invalidate_menus, seed};
use laravel::cache;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

const VERSION_KEY: &str = "csgt-cancerbero:menu-version";

async fn version() -> laravel::Result<i64> {
    Ok(cache::get::<i64>(VERSION_KEY).await?.unwrap_or(0))
}

#[laravel::test(app = common::create)]
async fn invalidating_bumps_the_menu_version(_app: Application) -> laravel::Result<()> {
    assert_eq!(version().await?, 0);

    invalidate_menus().await?;
    invalidate_menus().await?;

    assert_eq!(version().await?, 2);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn seeding_invalidates_the_menus_and_nothing_else(_app: Application) -> laravel::Result<()> {
    cache::put("somebody-elses-key", "kept", 1.hour()).await?;

    seed::all(common::SAMPLE_SECTIONS).await?;

    assert_eq!(version().await?, 1);
    assert_eq!(
        cache::get::<String>("somebody-elses-key").await?.as_deref(),
        Some("kept")
    );

    Ok(())
}
