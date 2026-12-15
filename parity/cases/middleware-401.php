<?php

// What the `cancerbero` route middleware answers, resolving the permission from the route's name.

require_once dirname(__DIR__) . '/lib.php';

use Composer\InstalledVersions;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Route;

return function ($app) {
    parity_connect($app);
    parity_create_users();
    parity_migrate($app, InstalledVersions::getInstallPath('csgt/cancerbero') . '/src/database/migrations');
    parity_define_app_models();
    $users = parity_seed_access();

    foreach (['catalogs.users.index', 'catalogs.users.edit', 'catalogs.user-roles.index', 'index.index'] as $name) {
        Route::get('/' . $name, fn () => 'ok')->middleware('cancerbero')->name($name);
    }

    $kernel = $app->make(Illuminate\Contracts\Http\Kernel::class);
    $call   = function (string $route) use ($kernel) {
        $response = $kernel->handle(Request::create('/' . $route, 'GET', [], [], [], ['HTTP_ACCEPT' => 'application/json']));

        return ['status' => $response->getStatusCode(), 'body' => $response->getStatusCode() === 200 ? $response->getContent() : json_decode($response->getContent(), true)];
    };

    $output = [];
    foreach (['guest' => null, 'nobody' => 'nobody', 'editor' => 'editor'] as $who => $name) {
        $name ? Auth::setUser($users[$name]) : Auth::forgetUser();
        foreach (['catalogs.users.index', 'catalogs.users.edit', 'catalogs.user-roles.index', 'index.index'] as $route) {
            $output[$who][$route] = $call($route);
        }
    }

    return $output;
};
