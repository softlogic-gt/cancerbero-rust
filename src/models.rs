//! Models of the cancerbero tables. The application's own `User` model stays in the application.

use laravel::model::model;
use laravel::time::Timestamp;

/// A named group of permissions that users are assigned (`roles`).
#[model]
pub struct Role {
    pub id: u64,
    pub name: String,
    pub description: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// A permission granted to a role, by `module_permission` name such as `catalogs.users.index`.
#[model]
pub struct RoleModulePermission {
    pub id: u64,
    pub role_id: u64,
    pub module_permission: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// A role assigned to a user (`user_roles`).
#[model]
pub struct UserRole {
    pub id: u64,
    pub user_id: u64,
    pub role_id: u64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// A part of the application that permissions apply to, such as `catalogs.users`. Keyed by `name`.
#[model]
pub struct Module {
    #[key]
    pub name: String,
    pub description: String,
}

/// An action, such as `index`, optionally grouped under a `parent` action. Keyed by `name`.
#[model]
pub struct Permission {
    #[key]
    pub name: String,
    pub parent: Option<String>,
    pub description: String,
}

/// A permission of a module, named `<module>.<permission>`. Keyed by `name`.
#[model]
pub struct ModulePermission {
    #[key]
    pub name: String,
}

impl ModulePermission {
    /// The module part of the name: everything before the last dot.
    #[must_use]
    pub fn module(&self) -> &str {
        self.name.rsplit_once('.').map_or("", |(module, _)| module)
    }

    /// The permission part of the name: everything after the last dot.
    #[must_use]
    pub fn permission(&self) -> &str {
        self.name
            .rsplit_once('.')
            .map_or(&self.name, |(_, permission)| permission)
    }
}

/// An entry of the sidebar menu (`menus`). Its `route` is the permission that shows it, or a header's module.
#[model]
pub struct Menu {
    pub id: u64,
    pub name: String,
    pub order: i32,
    pub parent_route: Option<String>,
    pub route: Option<String>,
    pub icon: Option<String>,
    pub has_children: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
