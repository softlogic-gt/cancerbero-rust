<?php

// Cancerbero::can(), crudPermissions(), isGod() and godRole() for a guest and for users with different roles.

require_once dirname(__DIR__) . '/lib.php';

use Composer\InstalledVersions;
use Csgt\Cancerbero\Cancerbero;
use Illuminate\Support\Facades\Auth;

return function ($app) {
    parity_connect($app);
    parity_create_users();
    parity_migrate($app, InstalledVersions::getInstallPath('csgt/cancerbero') . '/src/database/migrations');
    parity_define_app_models();
    $users = parity_seed_access();

    $describe = fn () => [
        'can_users_index' => Cancerbero::can('catalogs.users.index'),
        'can_users_edit'  => Cancerbero::can('catalogs.users.edit'),
        'can_sales_index' => Cancerbero::can('reports.sales.index'),
        'crud'            => Cancerbero::crudPermissions('catalogs.users')->toArray(),
        'is_god'          => Cancerbero::isGod(),
    ];

    $output = ['god_role' => Cancerbero::godRole(), 'guest' => $describe()];
    foreach ($users as $name => $user) {
        Auth::setUser($user);
        $output[$name] = $describe();
    }

    return $output;
};
