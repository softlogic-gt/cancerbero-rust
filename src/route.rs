use laravel::auth::Authenticatable;
use laravel::routing::Route;

use crate::Cancerbero;

/// Declares the permission a route needs where the route is registered.
pub trait RoutePermission {
    /// Require the permission of `requirement` for this route instead of the one its handler path
    /// names, which an inherited `Cancerbero` middleware would require.
    ///
    /// ```ignore
    /// route.get("/home", home::index).permission(Acl::requires("index.index"));
    /// ```
    fn permission<U: Authenticatable>(&mut self, requirement: Cancerbero<U>) -> &mut Self;
}

impl RoutePermission for Route {
    fn permission<U: Authenticatable>(&mut self, requirement: Cancerbero<U>) -> &mut Self {
        self.without_middleware::<Cancerbero<U>>().middleware(requirement)
    }
}
