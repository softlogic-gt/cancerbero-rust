mod common;

use csgt_cancerbero::models::{Module, ModulePermission, Permission, Role, RoleModulePermission, UserRole};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test(app = common::create)]
async fn roles_are_created_and_found_by_id(_app: Application) -> laravel::Result<()> {
    let role = create!(Role {
        name: "Editors",
        description: "Edit the catalogs"
    })
    .await?;

    let found = Role::find(role.id).await?.expect("the role exists");

    assert_eq!(found.name, "Editors");
    assert_eq!(found.description, "Edit the catalogs");
    assert!(found.created_at.is_some());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn modules_permissions_and_module_permissions_are_keyed_by_name(_app: Application) -> laravel::Result<()> {
    create!(Module {
        name: "catalogs.users",
        description: "Catalogs - Users"
    })
    .await?;
    create!(Permission {
        name: "index",
        parent: None::<String>,
        description: "List"
    })
    .await?;
    create!(Permission {
        name: "data",
        parent: "index",
        description: "Table data"
    })
    .await?;
    create!(ModulePermission {
        name: "catalogs.users.data"
    })
    .await?;

    let module = Module::find("catalogs.users").await?.expect("the module exists");
    let data = Permission::find("data").await?.expect("the permission exists");
    let module_permission = ModulePermission::find("catalogs.users.data")
        .await?
        .expect("the row exists");

    assert_eq!(module.description, "Catalogs - Users");
    assert_eq!(data.parent.as_deref(), Some("index"));
    assert_eq!(module_permission.module(), "catalogs.users");
    assert_eq!(module_permission.permission(), "data");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn grants_and_assignments_point_at_a_role(_app: Application) -> laravel::Result<()> {
    let user = common::make_user("ana").await?;
    let role = create!(Role {
        name: "Editors",
        description: ""
    })
    .await?;

    create!(RoleModulePermission {
        role_id: role.id,
        module_permission: "catalogs.users.index"
    })
    .await?;
    create!(UserRole {
        user_id: user.id,
        role_id: role.id
    })
    .await?;

    let grants = RoleModulePermission::query().get().await?;
    let assignments = UserRole::query().get().await?;

    assert_eq!(grants.len(), 1);
    assert_eq!(grants[0].module_permission, "catalogs.users.index");
    assert_eq!(assignments[0].user_id, user.id);

    Ok(())
}

// Tables created by the PHP package hold `timestamp` columns; the models must read them too.
#[laravel::test(app = common::create)]
async fn roles_read_the_timestamp_columns_php_created(_app: Application) -> laravel::Result<()> {
    laravel::db::query!("ALTER TABLE roles MODIFY created_at timestamp NULL, MODIFY updated_at timestamp NULL")
        .statement()
        .await?;
    let role = create!(Role {
        name: "Editors",
        description: ""
    })
    .await?;

    assert!(Role::find(role.id).await?.is_some_and(|role| role.created_at.is_some()));

    Ok(())
}
