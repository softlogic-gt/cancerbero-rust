mod common;

use csgt_cancerbero::{ALL, INDEX, MenuPermission, Permissions, REPORT, Section};
use serde_json::Value;

#[test]
fn the_permission_lists_are_the_ones_csgt_module_defines() {
    assert_eq!(
        ALL,
        [
            "index", "create", "store", "edit", "update", "destroy", "data", "detail"
        ]
    );
    assert_eq!(INDEX, ["index"]);
    assert_eq!(REPORT, ["index", "store"]);
}

#[test]
fn a_section_has_every_permission_and_an_index_menu_entry_unless_told_otherwise() {
    let section = Section::new("Users", "Catalogs - Users", "catalogs.users", 100);

    assert_eq!(section.permission_names(), ALL);
    assert_eq!(section.menu_permission, MenuPermission::Permission("index"));
    assert_eq!(section.icon, None);
    assert_eq!(section.parent_module, None);
}

#[test]
fn each_kind_of_permissions_names_its_list() {
    let names = |permissions| {
        Section::new("a", "b", "c", 1)
            .permissions(permissions)
            .permission_names()
            .to_vec()
    };

    assert_eq!(names(Permissions::All), ALL);
    assert_eq!(names(Permissions::Index), INDEX);
    assert_eq!(names(Permissions::Report), REPORT);
    assert_eq!(names(Permissions::Custom(&["index", "export"])), ["index", "export"]);
    assert!(names(Permissions::None).is_empty());
    assert!(names(Permissions::Custom(&[])).is_empty());
}

#[test]
fn the_sample_sections_are_the_ones_php_ran() {
    let ours: Vec<Value> = common::SAMPLE_SECTIONS.iter().map(common::php_section).collect();

    assert_eq!(Value::Array(ours), common::fixture("seeders")["sections"]);
    assert_eq!(
        Value::Array(common::SAMPLE_SECTIONS.iter().map(common::php_section).collect()),
        common::fixture("role-menu")["sections"]
    );
}

#[test]
fn a_section_names_its_module_permissions_and_its_menu_route() {
    let users = Section::new("Users", "", "catalogs.users", 1);
    let export = Section::new("Export", "", "reports.export", 1)
        .permissions(Permissions::Custom(&["index", "export"]))
        .menu_permission(MenuPermission::Permission("export"));
    let header = Section::new("Catalogs", "", "catalogs", 1).permissions(Permissions::None);
    let hidden = Section::new("Audit", "", "audit", 1).menu_permission(MenuPermission::None);

    assert_eq!(users.module_permissions()[0], "catalogs.users.index");
    assert_eq!(users.module_permissions().len(), 8);
    assert_eq!(
        export.module_permissions(),
        ["reports.export.index", "reports.export.export"]
    );
    assert!(header.module_permissions().is_empty());

    assert_eq!(users.menu_route().as_deref(), Some("catalogs.users.index"));
    assert_eq!(export.menu_route().as_deref(), Some("reports.export.export"));
    assert_eq!(header.menu_route().as_deref(), Some("catalogs"));
    assert_eq!(hidden.menu_route(), None);
    assert!(header.is_header());
    assert!(!users.is_header());
}
