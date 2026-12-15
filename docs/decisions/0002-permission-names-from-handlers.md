# 0002. Permission names come from the handler path, with a per-route override

- Status: accepted
- Date: 2026-12-15

## Context

PHP asks `Route::currentRouteName()` (`catalogs.users.edit`) and looks that text up in `role_module_permissions.module_permission`. `laravel-rust` routes have no names: the only thing a middleware knows about the matched route is `request.current_route().handler()`, a string such as `app::http::handlers::catalogs::users::edit` (`docs/routing.md`, "Accessing the current route"). DECISIONES D3 chose a rule plus an explicit override so that the data of existing apps does not change.

Investigated in `laravel-rust` 0.3.0:

- A route carries no metadata. `Route` has `middleware`, `without_middleware`, `with_head` and the scoped-binding switches; `RouteIdentity` holds the handler, URI, domain, group and head. There is nowhere to hang a permission name.
- `#[middleware]` supports parameters (`ensure_role(Role::Admin)`), but the macro rejects generic functions, and a group middleware plus a route middleware both run.
- `Route::without_middleware::<M>()` removes middleware of type `M` that the route inherited from its groups, and a `middleware(..)` call after it is kept (`routing/router.rs`, `MiddlewareGroup::remove`).
- The type of the application's `User` is unknown to the package, and `laravel::auth` exposes no type-erased user id (`laravel_http::auth::user_id` exists but is not re-exported). So the middleware must be generic over `U: Authenticatable`, which `#[middleware]` cannot express.

## Decision

1. **Rule.** `permission_name(handler, prefix)`: strip the configured prefix (`CANCERBERO_HANDLER_PREFIX`, default `app::http::handlers::`) and turn `::` into `.`. A handler outside the prefix, a closure, or a route without a handler (`view about`, a redirect) has no name.
2. **Override.** `Cancerbero::<U>::requires("catalogs.user-roles.index")` is the same middleware with a fixed name. `RoutePermission::permission` applies it where the route is registered: it removes the inherited `Cancerbero<U>` and adds the declared one, so the declared name wins:

   ```rust
   route.middleware((Authenticate, Acl::new())).group(|route| {
       route.get("/catalogs/users", users::index);                               // catalogs.users.index
       route.get("/home", home::index).permission(Acl::requires("index.index")); // declared
   });
   ```

   The override covers names with hyphens or capitals, names that do not follow the folder, handlers of other crates (a package declares the permission of its own routes), and several routes sharing one permission.
3. **Fail closed.** A route with neither a name from the rule nor a declared one answers `401` (as PHP does for an unnamed route), with a message that tells the developer which handler needs a declaration.
4. **Order.** `Authenticate` runs first. A guest that reaches `Cancerbero` anyway gets `401 Unauthenticated.` and never the permission name; PHP answered a guest with `401 (permission)`, which leaks the name (`parity/cases/middleware-401.php`).
5. **Message.** `Missing permission (catalogs.users.edit)`. The JSON body carries it in `message`. The framework's HTML error page shows only `401 Unauthorized`, even from a custom `errors/401.html` (it receives `message = "Unauthorized"`); only `403` shows the message. A typed error with a renderer could add the name to HTML pages if an app wants it.

## Consequences

- Existing `role_module_permissions` data keeps working when handlers are organised like the PHP route names.
- Apps write `type Acl = Cancerbero<User>;` once. Without that type parameter the package would need the `laravel_http` internals.
- Nothing checks at boot that every route has a permission in the database; a typo in a declaration shows up as a `401` for everyone.
- Worth proposing upstream (D21): route metadata or a type-erased user id in `laravel::auth`.
