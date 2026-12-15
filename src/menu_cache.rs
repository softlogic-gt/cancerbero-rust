use laravel::cache;
use laravel::prelude::*;

const VERSION_KEY: &str = "csgt-cancerbero:menu-version";

/// The cache has no "forever": entries live this long (PHP: `rememberForever`).
pub(crate) fn lifetime() -> laravel::time::Span {
    365.days()
}

/// The version that the cached menus are stored under.
#[cfg(feature = "menu")]
pub(crate) async fn version() -> laravel::Result<i64> {
    Ok(cache::get::<i64>(VERSION_KEY).await?.unwrap_or(0))
}

/// Discards every cached menu, so the next request of each user builds it again.
///
/// Call it after changing what menus depend on: `roles`, `user_roles`, `role_module_permissions`
/// or `menus`. The [seeders](crate::seed) call it. Unlike PHP's `Cache::flush()`, it leaves every
/// other cache entry alone.
///
/// It bumps a version that is part of the cache key; old entries are never read again and expire
/// by themselves. The `memory` cache store lives in each process, so a command cannot
/// invalidate a running server's menus with it: use the `database` or `redis` store.
///
/// # Errors
///
/// Fails when the cache store does.
pub async fn invalidate_menus() -> laravel::Result<()> {
    cache::increment_or_add(VERSION_KEY, 1, lifetime()).await?;

    Ok(())
}
