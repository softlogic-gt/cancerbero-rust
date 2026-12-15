<?php

// Csgt\Utils\Menu::menuForRole() and nodes() (unmodified) for users with different roles, on menus the csgt/ui seeders made.

require_once dirname(__DIR__) . '/lib.php';

use Composer\InstalledVersions;
use Csgt\Utils\Menu;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Facade;
use Illuminate\Support\Facades\Route;

return function ($app) {
    parity_connect($app);
    parity_create_users();
    parity_migrate($app, InstalledVersions::getInstallPath('csgt/cancerbero') . '/src/database/migrations');
    parity_define_app_models();
    parity_define_seeding_models();
    $sections = parity_sample_sections();
    parity_load_upstream($sections);

    $now = now();
    foreach ([1 => 'god', 2 => 'editor', 3 => 'reporter', 4 => 'mixed'] as $id => $name) {
        DB::table('roles')->insert(['id' => $id, 'name' => $name, 'description' => $name, 'created_at' => $now, 'updated_at' => $now]);
    }
    parity_run_seeder(\Database\Seeders\DatabaseSeeder::class, $app);
    parity_run_seeder(\Database\Seeders\GodSeeder::class, $app);

    // Grants beyond the god's. `catalogs.users.create` and `audit.index` have no menu row.
    foreach ([
        [2, 'catalogs.users.index'], [2, 'catalogs.users.create'],
        [3, 'reports.sales.index'], [3, 'reports.history.index'],
        [4, 'catalogs.roles.index'], [4, 'index.index'], [4, 'audit.index'], [4, 'catalogs.users.index'],
    ] as [$role, $name]) {
        DB::table('role_module_permissions')->insert(['role_id' => $role, 'module_permission' => $name, 'created_at' => $now, 'updated_at' => $now]);
    }

    $roles = ['nobody' => [], 'god' => [1], 'editor' => [2], 'reporter' => [3], 'editor_and_reporter' => [2, 3], 'mixed_and_editor' => [4, 2]];
    $users = [];
    foreach ($roles as $name => $roleIds) {
        $user = \App\Models\User::create(['name' => $name, 'email' => "$name@example.com", 'password' => 'x']);
        foreach ($roleIds as $roleId) {
            DB::table('user_roles')->insert(['user_id' => $user->id, 'role_id' => $roleId, 'created_at' => $now, 'updated_at' => $now]);
        }
        $users[$name] = $user;
    }

    // `nodes()` reads the current route's name: serve a route per name and call it as the user.
    $current = ['catalogs.users.edit', 'index.index', 'reports.history.index', 'dashboard'];
    foreach ($current as $name) {
        Route::get('/' . str_replace('.', '/', $name), fn () => response()->json(Menu::nodes()))->name($name);
    }
    foreach (DB::table('menus')->where('has_children', 0)->pluck('route') as $name) {
        if (!in_array($name, $current, true)) {
            Route::get('/' . str_replace('.', '/', $name), fn () => 'ok')->name($name);
        }
    }
    $router = $app['router'];

    $output = [];
    foreach ($users as $name => $user) {
        Auth::setUser($user);
        $output[$name] = ['menu' => Menu::menuForRole()->toArray(), 'nodes' => []];
        foreach ($current as $route) {
            $request = Request::create('/' . str_replace('.', '/', $route));
            $app->instance('request', $request);
            Facade::clearResolvedInstance('request');
            $output[$name]['nodes'][$route] = json_decode($router->dispatch($request)->getContent(), true);
        }
    }

    return ['sections' => $sections, 'users' => $output];
};
