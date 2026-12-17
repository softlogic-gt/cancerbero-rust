//! Role-based access control for CSGT apps: modules, permissions, roles and a route permission middleware.

pub mod adopt;
mod cancerbero;
mod config;
#[cfg(feature = "crud")]
mod crud;
pub mod god;
#[cfg(feature = "menu")]
pub mod menu;
mod menu_cache;
pub mod models;
mod name;
mod route;
mod sections;
pub mod seed;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

pub use self::cancerbero::{Cancerbero, CrudPermissions};
pub use self::config::{CancerberoConfig, GodConfig};
#[cfg(feature = "crud")]
pub use self::crud::CancerberoPermissions;
pub use self::menu_cache::invalidate_menus;
pub use self::name::permission_name;
pub use self::route::RoutePermission;
pub use self::sections::{ALL, INDEX, MenuPermission, Permissions, REPORT, Section};

laravel::db::migrations!(fn migrations = "database/migrations");

/// Registers the package in an application: `providers.add(csgt_cancerbero::CancerberoServiceProvider)`.
pub struct CancerberoServiceProvider;

impl ServiceProvider for CancerberoServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.migrations().add(migrations());
    }
}
