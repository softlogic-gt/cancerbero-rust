use csgt_cancerbero::permission_name;

const PREFIX: &str = "app::http::handlers::";

#[test]
fn the_prefix_goes_and_paths_become_dotted_names() {
    for (handler, name) in [
        ("app::http::handlers::catalogs::users::edit", "catalogs.users.edit"),
        ("app::http::handlers::catalogs::roles::data", "catalogs.roles.data"),
        ("app::http::handlers::reports::sales::index", "reports.sales.index"),
        ("app::http::handlers::home::index", "home.index"),
    ] {
        assert_eq!(permission_name(handler, PREFIX).as_deref(), Some(name), "{handler}");
    }
}

#[test]
fn handlers_outside_the_prefix_have_no_name() {
    assert_eq!(permission_name("csgt_admin::http::users::index", PREFIX), None);
    assert_eq!(permission_name("view about", PREFIX), None);
    assert_eq!(permission_name("redirect 302 Found → /posts", PREFIX), None);
}

#[test]
fn closures_have_no_name() {
    assert_eq!(
        permission_name("app::http::handlers::users::index::{{closure}}", PREFIX),
        None
    );
    assert_eq!(permission_name("app::routes::web::routes::{{closure}}", PREFIX), None);
}

#[test]
fn the_prefix_may_be_configured() {
    assert_eq!(
        permission_name("shop::handlers::cart::add", "shop::handlers::").as_deref(),
        Some("cart.add")
    );
}

#[test]
fn nothing_after_the_prefix_is_not_a_name() {
    assert_eq!(permission_name(PREFIX, PREFIX), None);
}
