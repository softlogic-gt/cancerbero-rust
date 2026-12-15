/// The permission a handler needs by default: the handler's path without `prefix`, with `::` as `.`.
///
/// `app::http::handlers::catalogs::users::edit` is `catalogs.users.edit`. Returns `None` for what
/// has no such path: a handler outside the prefix, a closure, or a route that isn't a handler.
#[must_use]
pub fn permission_name(handler: &str, prefix: &str) -> Option<String> {
    let path = handler.strip_prefix(prefix).filter(|path| !path.is_empty())?;

    if path.contains(['{', ' ']) {
        return None;
    }

    Some(path.replace("::", "."))
}
