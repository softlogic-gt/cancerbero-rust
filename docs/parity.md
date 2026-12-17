# Parity with `csgt/cancerbero` `v8.1.0`

One row per PHP feature. Status: `todo (pending decision)` (waiting for the user), `done`, `changed` (done, deliberately different), `moved` (belongs to another package), or `dropped` (with the reason).

The fixtures in `parity/fixtures/` come from `parity/run.sh`, which installs the PHP package and runs it against a throwaway MySQL 8.4.

## Names

| PHP | Rust |
|---|---|
| `Cancerbero::can($routeName)` | `Cancerbero::<User>::can(&request, permission).await?` |
| `Cancerbero::crudPermissions($module)` | `Cancerbero::<User>::crud_permissions(&request, module).await?` → `CrudPermissions { create, update, destroy }`; with feature `crud`, `CancerberoPermissions<User>` hands it to `csgt-crud` (god role: all) |
| `Cancerbero::isGod()` | `Cancerbero::<User>::is_god(&request).await?` |
| `Cancerbero::godRole()` | `Cancerbero::<User>::god_role()` |
| `CancerberoMW` (`cancerbero` alias) | `Cancerbero::<User>::new()` as route middleware |
| `Route::currentRouteName()` | `permission_name(handler, prefix)`, or `Cancerbero::requires(name)` |
| `Auth::user()->roleIds()` | `user_roles` queried by the user's id |
| `backdoor_role` | `CANCERBERO_GOD_ROLE` |

## Features

| PHP | Rust | Test | Status |
|---|---|---|---|
| `Cancerbero::can`: guest is `false` | `can` | `checks::a_guest_can_do_nothing` | done |
| `can`: any role of the user with a `role_module_permissions` row for the name | `can` | `checks::every_user_matches_what_php_answers` | done |
| `can`: no special case for the god role | `can` | `checks::every_user_matches_what_php_answers`, `middleware::the_god_role_is_not_special_for_routes` | done |
| `crudPermissions`: `create`, `update`, `destroy` only (`edit`, `store` are not included) | `CrudPermissions` has three fields | `checks::every_user_matches_what_php_answers` | done |
| `crudPermissions` feeding `setPermissions` of `csgt/crud` | `CancerberoPermissions<U>` (feature `crud`) implements `csgt_crud::Permissions`; god role gets all, which PHP's `crudPermissions` did not | `crud::*` | done ([ADR 0008](decisions/0008-crud-permissions-bridge.md)) |
| `isGod`: guest is `false`; true when the user has the god role | `is_god` | `checks::every_user_matches_what_php_answers` | done |
| `godRole()` reads `csgtcancerbero.backdoor_role` (default `1`) | `god_role()` reads `CancerberoConfig` | `checks::the_god_role_is_one_unless_configured`, `checks::the_god_role_is_configurable` | done |
| `CancerberoMW`: route name is the permission | handler path rule | `permission_name::*`, `middleware::a_user_with_the_grant_gets_through` | changed (routes have no names; [ADR 0002](decisions/0002-permission-names-from-handlers.md)) |
| `CancerberoMW`: `abort(401, ' (name)')` | `401`, message `Missing permission (name)` | `middleware::the_401_body_names_the_permission_in_json_too`, `middleware::a_user_without_roles_gets_a_401_naming_the_permission` | changed (the message has a prefix; the HTML error page shows only the status) |
| `CancerberoMW` for a guest (no `auth` before it): `401 (name)` | `401 Unauthenticated.`, no name | `middleware::a_guest_never_learns_the_permission_name` | changed (PHP leaks the name) |
| Route without a name: `can(null)` is `false`, `401` | `401` naming the handler | `middleware::handlers_outside_the_prefix_need_a_declared_permission` | done |
| Hyphenated and out-of-folder names | `.permission(Cancerbero::requires(..))` | `middleware::hyphenated_names_are_declared`, `middleware::a_declared_permission_beats_the_rule` | changed (declared per route) |
| Handlers of other crates, shared permissions | `.permission(..)` | `middleware::handlers_outside_the_prefix_need_a_declared_permission`, `middleware::two_routes_can_share_a_permission` | changed |
| `CancerberoServiceProvider::boot`: `aliasMiddleware('cancerbero')` | `Cancerbero<U>` is used by type, there is no alias | | dropped (no string aliases) |
| `boot`: `AliasLoader` alias `Cancerbero`, `register`: singleton `cancerbero`, `provides()` | associated functions on `Cancerbero<U>`, no container binding | | dropped (no facades) |
| `boot`: `mergeConfigFrom`, `publishes` config | `CancerberoConfig` section, discovered by the provider | `checks::the_god_role_is_configurable` | done |
| `boot`: `publishes` migrations | the provider registers the migrations | `schema::*` | done |
| config `backdoor_role` | `CANCERBERO_GOD_ROLE` | `checks::the_god_role_is_configurable` | done |
| config `template` (`layouts.app`) | | | dropped (a Blade layout name) |
| `Models\Role` | `models::Role` | `models::roles_are_created_and_found_by_id` | done |
| `Models\RoleModulePermission` | `models::RoleModulePermission` | `models::grants_and_assignments_point_at_a_role` | done |
| `Models\UserRole` | `models::UserRole` | `models::grants_and_assignments_point_at_a_role` | done |
| `Models\Module` (key `name`) | `models::Module` (`#[key] name`) | `models::modules_permissions_and_module_permissions_are_keyed_by_name` | done |
| `Models\Permission` (key `name`) | `models::Permission` | same | done |
| `Models\ModulePermission` (key `name`, appends `module`, `permission`) | `models::ModulePermission`, `module()`, `permission()` | same | done |
| `App\Models\Menu\Menu` (from `csgt/utils`) | `models::Menu` | `seeding::seeding_leaves_the_tables_php_leaves` | done |
| relations `Role::role_module_permissions`, `RoleModulePermission::role`, `Module::permissions`/`modulepermissions` (the latter point at a missing class), `Permission::parent` | | | dropped (nothing in the seeders or the menu uses them; query the tables) |
| `CsgtModule` (name, description, module, menuOrder, icon, parentModule, permissions, menuPermission) | `Section` (`Section::new(..).icon(..).parent(..).permissions(..).menu_permission(..)`), `const fn`s | `sections::*` | done (`menu_order` is `i32`) |
| `CsgtModule::ALL`, `INDEX`, `REPORT` | `ALL`, `INDEX`, `REPORT`, and `Permissions::{All, Index, Report, Custom, None}` | `sections::the_permission_lists_are_the_ones_csgt_module_defines`, `sections::each_kind_of_permissions_names_its_list` | done |
| `menuPermission` `0` (no menu entry) | `MenuPermission::None`; the default `'index'` is `MenuPermission::Permission("index")` | `sections::a_section_names_its_module_permissions_and_its_menu_route` | done |
| `Sections.php` (the application's `get()` collection) | an application constant `&[Section]` | `sections::the_sample_sections_are_the_ones_php_ran` | changed (data, not a class) |
| `MakeCommand` trait, `MakeCancerberoCommand` (`make:csgtcancerbero`), `Console/stubs/make/models/*` | the models ship in `models` | | dropped (they generate PHP subclasses of the package's models; nothing to subclass) |
| `Console/stubs/make/models/User.stub` (`roles()`, `roleIds()`) | the application's `User` stays in the app | | app responsibility (the `csgt-utils` app template) |
| `Console\MigrateSchemaCommand`, `Migration\*` (`cancerbero:migrate-schema`) | | | dropped (stays in PHP, D12) |

## Migrations

All of them are replaced by one forward migration per table in the final shape ([ADR 0003](decisions/0003-schema-strategy.md)); `tests/schema.rs` compares each table with `parity/fixtures/schema-final.json`.

| PHP migration | Rust migration | Test | Status |
|---|---|---|---|
| `2014_12_15_091639_create_modules_table` + `add_names` | `2014_12_15_000001_create_modules_table` | `schema::modules_match_php` | changed (one step, same shape) |
| `2014_12_15_091721_create_permissions_table` + `add_names` | `2014_12_15_000002_create_permissions_table` | `schema::permissions_match_php` | changed |
| `2014_12_15_092126_create_roles_table` | `2014_12_15_000003_create_roles_table` | `schema::roles_match_php` | changed (`timestamp` columns are `datetime(6)`) |
| `2014_12_15_092707_create_module_permissions_table` + `add_names` | `2014_12_15_000004_create_module_permissions_table` | `schema::module_permissions_match_php` | changed |
| `2014_12_15_092743_create_role_module_permissions_table` + `add_names` | `2014_12_15_000005_create_role_module_permissions_table` | `schema::role_module_permissions_match_php` | changed |
| `2014_12_15_092911_create_user_roles_table` | `2014_12_15_000006_create_user_roles_table` | `schema::user_roles_match_php` | changed |
| `2016_08_28_183053_create_password_histories_table` | `2014_12_15_000007_create_password_histories_table` | `schema::password_histories_match_php` | changed |
| `2015_03_09_175117_create_menu_table` + `add_names` | `2014_12_15_000008_create_menus_table` | `schema::menus_match_php` | changed |
| `2020_07_02_223053_alter_users_add_active` | `2014_12_15_000009_add_active_to_users_table` | `schema::users_gain_the_active_column` | changed |
| `2021_06_17_085200_add_names_to_cancerbero` (`down()` is `dd`) | folded into the migrations above | | changed (no history; no `down`) |
| `migrations` ledger table | same table, same columns | `schema::the_migrations_table_has_the_shape_php_uses` | done (see ADR 0003 for the collision with PHP's) |

## Seeders (`csgt/ui` stubs)

Fixtures: `parity/fixtures/seeders.json`, from the unmodified stubs in `parity/upstream/seeders/` run against a sample `Sections`. Rust: `csgt_cancerbero::seed` ([ADR 0004](decisions/0004-seeding-api.md)).

| PHP | Rust | Test | Status |
|---|---|---|---|
| `ModulesSeeder` (truncate; one module per section with permissions) | `seed::modules` | `seeding::seeding_leaves_the_tables_php_leaves` | done |
| `PermissionsSeeder` (the nine fixed permissions, with parents and Spanish descriptions) | `seed::permissions` | same | done |
| `ModulePermissionsSeeder` (`module.permission`) | `seed::module_permissions` | same | done (a numeric permission has no counterpart) |
| `MenuSeeder` (route `module.menuPermission`, or the module for a header; `has_children`; `parent_route`; order; none when `menuPermission` is `0`) | `seed::menus` | same | done |
| `MenuSeeder`'s `Cache::flush()` | `invalidate_menus()` | `invalidation::seeding_invalidates_the_menus_and_nothing_else` | changed (menu cache only, [ADR 0005](decisions/0005-menu-cache-versioning.md)) |
| `DatabaseSeeder` (the four above, then `Cache::flush()`) | `seed::all` | `seeding::seeding_leaves_the_tables_php_leaves`, `seeding::seeding_twice_gives_the_same_tables` | changed (same flush difference) |
| `GodSeeder` (role 1 gets every module permission) | `seed::god`, role from `CANCERBERO_GOD_ROLE` | `seeding::the_god_seeder_grants_every_module_permission_to_the_god_role`, `seeding::the_god_role_follows_the_configuration` | changed (configured role; adds and removes instead of delete-all and insert-all; a missing role is an error) |
| `InitialSeeder` (roles 1 and 2, a god user with a fixed password, the god grants) | `seed::god_user` and `csgt:god --init` ([ADR 0007](decisions/0007-god-user.md)) | `god_user::*`, `god_env::*`, `god_command::*` | changed (the password comes from `.env`, generated per project; no shared credential) |

## Menu (`csgt/utils` `Menu`, feature `menu`)

Fixtures: `parity/fixtures/role-menu.json`, from the unmodified `Menu.php` in `parity/upstream/utils/`. Rust: `csgt_cancerbero::menu` ([ADR 0005](decisions/0005-menu-cache-versioning.md)).

| PHP | Rust | Test | Status |
|---|---|---|---|
| `Menu::menuForRole()` | `menu::menu_for_role(user_id)` | `menu::the_menu_of_each_user_is_the_one_php_builds` | done (a parent chain that loops ends instead of recursing) |
| `Menu::nodes()` (selected = current route with its last segment replaced by `index`) | `menu::nodes(user_id, current, url, label)`, `Cancerbero::<U>::menu_nodes(&request, url, label)` | `menu::the_nodes_of_each_user_are_the_ones_php_builds`, `menu::a_handler_gets_the_nodes_of_the_logged_in_user_with_its_route_active` | done (the URL and the label come from closures: routes have no names) |
| `rememberForever('menu-collection-v2-<id>')` | per user, versioned, 365 days | `menu::the_menu_is_cached_until_it_is_invalidated` | changed (no forever in the cache; invalidation bumps a version) |
| a cycle recurses forever (`Menu::tree`) | `csgt_menu::MenuError` is logged and the menu is empty | `menu::a_menu_that_loops_is_empty_instead_of_an_error` | changed |
| `Menu::tree()` | `csgt_menu::nodes` | | moved (csgt-menu) |
| `Menu::menu()` (HTML), `Menu::json()` (the old sidebar JSON) | | | dropped (legacy: `<csgt-layout :menu>` takes `nodes`; `csgt_menu::render_html` renders the HTML from `menu_for_role` rows) |

## Adopting a PHP database

| PHP | Rust | Test | Status |
|---|---|---|---|
| none (PHP and Rust share one `migrations` ledger) | `csgt:adopt` ([ADR 0006](decisions/0006-adopt.md)) | `adopt::*` | done (Rust only) |
