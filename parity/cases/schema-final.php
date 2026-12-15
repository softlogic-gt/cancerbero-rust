<?php

// The tables after every cancerbero migration, including 2021_06_17_085200_add_names_to_cancerbero.

require_once dirname(__DIR__) . '/lib.php';

use Composer\InstalledVersions;

return function ($app) {
    parity_connect($app);
    parity_create_users();
    parity_migrate($app, InstalledVersions::getInstallPath('csgt/cancerbero') . '/src/database/migrations');

    $tables = ['modules', 'permissions', 'module_permissions', 'roles', 'role_module_permissions',
               'user_roles', 'password_histories', 'menus', 'users', 'migrations'];

    $output = [];
    foreach ($tables as $table) {
        $output[$table] = parity_describe($table);
    }
    $output['migrations_ran'] = array_map(
        fn ($row) => $row->migration,
        \Illuminate\Support\Facades\DB::select('SELECT migration FROM migrations ORDER BY id')
    );

    return $output;
};
