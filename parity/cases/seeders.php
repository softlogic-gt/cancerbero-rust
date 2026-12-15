<?php

// The csgt/ui seeders (unmodified stubs) run against a sample Sections: what they leave in the tables.

require_once dirname(__DIR__) . '/lib.php';

use Composer\InstalledVersions;
use Illuminate\Support\Facades\DB;

return function ($app) {
    parity_connect($app);
    parity_create_users();
    parity_migrate($app, InstalledVersions::getInstallPath('csgt/cancerbero') . '/src/database/migrations');
    parity_define_app_models();
    parity_define_seeding_models();
    $sections = parity_sample_sections();
    parity_load_upstream($sections);

    $now = now();
    DB::table('roles')->insert(['id' => 1, 'name' => 'god', 'description' => 'god', 'created_at' => $now, 'updated_at' => $now]);
    DB::table('roles')->insert(['id' => 2, 'name' => 'editor', 'description' => 'editor', 'created_at' => $now, 'updated_at' => $now]);

    // Rows the seeders must replace (stale) or leave alone (the editor's grant).
    DB::table('modules')->insert(['name' => 'stale', 'description' => 'stale']);
    DB::table('permissions')->insert(['name' => 'stale', 'parent' => null, 'description' => 'stale']);
    DB::table('module_permissions')->insert(['name' => 'stale.index']);
    DB::table('menus')->insert(['name' => 'stale', 'order' => 1, 'route' => 'stale.index', 'has_children' => 0]);
    DB::table('role_module_permissions')->insert([
        ['role_id' => 1, 'module_permission' => 'stale.index', 'created_at' => $now, 'updated_at' => $now],
        ['role_id' => 2, 'module_permission' => 'catalogs.users.index', 'created_at' => $now, 'updated_at' => $now],
    ]);

    $snapshot = fn () => [
        'modules'                 => parity_rows('modules', 'name'),
        'permissions'             => parity_rows('permissions', 'name'),
        'module_permissions'      => parity_rows('module_permissions', 'name'),
        'menus'                   => parity_rows('menus', 'id'),
        // The ids follow the order INSERT ... SELECT reads module_permissions in, which is not defined.
        'role_module_permissions' => array_map(
            function ($row) { unset($row['id']); return $row; },
            parity_rows('role_module_permissions', 'module_permission', 'role_id')
        ),
    ];

    parity_run_seeder(\Database\Seeders\DatabaseSeeder::class, $app);
    $afterDatabase = $snapshot();

    parity_run_seeder(\Database\Seeders\GodSeeder::class, $app);

    return [
        'sections'       => $sections,
        'after_database' => $afterDatabase,
        'after_god'      => $snapshot(),
    ];
};
