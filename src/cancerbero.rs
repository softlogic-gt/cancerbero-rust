use std::marker::PhantomData;

use laravel::auth::Authenticatable;
use laravel::db;
use laravel::http::{Middleware, Next, Request, Response};

use crate::config::CancerberoConfig;
use crate::name::permission_name;

/// What a user may do with a module besides reading it. `edit` and `store` are not included, as in PHP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrudPermissions {
    pub create: bool,
    pub update: bool,
    pub destroy: bool,
}

/// Permission checks for the application's user type `U`, and the route middleware that applies them.
///
/// The package never sees the application's `User`, so name it once: `type Acl = Cancerbero<User>;`.
///
/// As middleware, `Acl::new()` requires the permission that the route's handler path names, and
/// `Acl::requires("catalogs.user-roles.index")` requires that one instead. Put it after `Authenticate`.
pub struct Cancerbero<U> {
    permission: Option<String>,
    user: PhantomData<fn() -> U>,
}

impl<U> Clone for Cancerbero<U> {
    fn clone(&self) -> Self {
        Self {
            permission: self.permission.clone(),
            user: PhantomData,
        }
    }
}

impl<U> Cancerbero<U> {
    /// Middleware that requires the permission named by the route's handler path.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            permission: None,
            user: PhantomData,
        }
    }

    /// Middleware that requires `permission`, whatever the route's handler is.
    #[must_use]
    pub fn requires(permission: impl Into<String>) -> Self {
        Self {
            permission: Some(permission.into()),
            user: PhantomData,
        }
    }

    /// The role that [`is_god`](Self::is_god) looks for.
    #[must_use]
    pub fn god_role() -> u64 {
        laravel::config().section::<CancerberoConfig>().god_role
    }
}

impl<U> Default for Cancerbero<U> {
    fn default() -> Self {
        Self::new()
    }
}

impl<U: Authenticatable> Cancerbero<U> {
    /// Whether any role of the logged-in user holds the permission. A guest holds none.
    ///
    /// The god role gets no special treatment here, as in PHP: it holds only the permissions granted to it.
    ///
    /// # Errors
    ///
    /// Fails when the user can't be resolved or the database can't be queried.
    pub async fn can(request: &Request, permission: &str) -> laravel::Result<bool> {
        let Some(user_id) = Self::user_id(request).await? else {
            return Ok(false);
        };

        let granted = db::query!(
            "SELECT 1 FROM role_module_permissions
             JOIN user_roles ON user_roles.role_id = role_module_permissions.role_id
             WHERE user_roles.user_id = {user_id} AND role_module_permissions.module_permission = {permission}
             LIMIT 1"
        )
        .select_one()
        .await?;

        Ok(granted.is_some())
    }

    /// Whether the user may `create`, `update` and `destroy` in a module, from the permissions
    /// `<module>.create`, `<module>.update` and `<module>.destroy`.
    ///
    /// # Errors
    ///
    /// Fails as [`can`](Self::can) does.
    pub async fn crud_permissions(request: &Request, module: &str) -> laravel::Result<CrudPermissions> {
        Ok(CrudPermissions {
            create: Self::can(request, &format!("{module}.create")).await?,
            update: Self::can(request, &format!("{module}.update")).await?,
            destroy: Self::can(request, &format!("{module}.destroy")).await?,
        })
    }

    /// Whether the logged-in user has the [god role](Self::god_role).
    ///
    /// # Errors
    ///
    /// Fails as [`can`](Self::can) does.
    pub async fn is_god(request: &Request) -> laravel::Result<bool> {
        let Some(user_id) = Self::user_id(request).await? else {
            return Ok(false);
        };
        let god_role = Self::god_role();

        let assigned =
            db::query!("SELECT 1 FROM user_roles WHERE user_id = {user_id} AND role_id = {god_role} LIMIT 1")
                .select_one()
                .await?;

        Ok(assigned.is_some())
    }

    /// The menu for `<csgt-layout :menu>` of the logged-in user, with the entry of the request's
    /// route active (see [`menu::nodes`](crate::menu::nodes)). A guest has no menu.
    ///
    /// The current permission is the one the handler's path names; a route that declares another
    /// with [`requires`](Self::requires) should call [`menu::nodes`](crate::menu::nodes) with it.
    ///
    /// # Errors
    ///
    /// Fails when the user can't be resolved or the database or the cache fails.
    #[cfg(feature = "menu")]
    pub async fn menu_nodes(
        request: &Request,
        url: impl Fn(&str) -> String,
        label: impl Fn(&str) -> String,
    ) -> laravel::Result<Vec<csgt_menu::Node>> {
        let Some(user_id) = Self::user_id(request).await? else {
            return Ok(Vec::new());
        };
        let prefix = laravel::config().section::<CancerberoConfig>().handler_prefix.clone();
        let current = request
            .current_route()
            .and_then(|route| permission_name(route.handler(), &prefix));

        crate::menu::nodes(user_id, current.as_deref(), url, label).await
    }

    /// The logged-in user's id, or `None` for a guest.
    async fn user_id(request: &Request) -> laravel::Result<Option<u64>> {
        let Some(user) = request.user::<U>().await? else {
            return Ok(None);
        };

        serde_json::to_value(user.auth_id())?
            .as_u64()
            .map(Some)
            .ok_or_else(|| laravel::abort_with(500, "csgt-cancerbero needs numeric user ids"))
    }

    /// The permission this middleware requires for the request's route.
    fn required(&self, request: &Request) -> Option<String> {
        if let Some(permission) = &self.permission {
            return Some(permission.clone());
        }

        let config = laravel::config();

        permission_name(
            request.current_route()?.handler(),
            &config.section::<CancerberoConfig>().handler_prefix,
        )
    }
}

impl<U: Authenticatable> Middleware for Cancerbero<U> {
    /// Lets the request through when the user holds the required permission, and answers `401`
    /// naming it otherwise. A guest gets a `401` without the name; `Authenticate` should run first.
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if !request.authenticated().await? {
            return Err(laravel::abort_with(401, "Unauthenticated."));
        }

        let Some(permission) = self.required(&request) else {
            let handler = request.current_route().map_or("no route", |route| route.handler());

            return Err(laravel::abort_with(
                401,
                format!("No permission is declared for the route ({handler})"),
            ));
        };

        if !Self::can(&request, &permission).await? {
            return Err(laravel::abort_with(401, format!("Missing permission ({permission})")));
        }

        Ok(next.run(request).await)
    }
}
