<?php

// Helpers shared by the cases. Cases run against the throwaway MySQL that run.sh starts.

use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

function parity_connect($app): void
{
    $app['config']->set('database.default', 'mysql');
    $app['config']->set('database.connections.mysql', [
        'driver'    => 'mysql',
        'host'      => getenv('PARITY_DB_HOST'),
        'port'      => 3306,
        'database'  => 'parity',
        'username'  => 'root',
        'password'  => 'password',
        'charset'   => 'utf8mb4',
        'collation' => 'utf8mb4_unicode_ci',
        'prefix'    => '',
        'strict'    => true,
    ]);
    DB::purge('mysql');

    foreach (DB::select('SHOW FULL TABLES') as $row) {
        $name = array_values((array) $row)[0];
        Schema::disableForeignKeyConstraints();
        Schema::drop($name);
        Schema::enableForeignKeyConstraints();
    }
}

// What `laravel new` creates: the table cancerbero's migrations hang off.
function parity_create_users(): void
{
    Schema::create('users', function ($table) {
        $table->id();
        $table->string('name');
        $table->string('email')->unique();
        $table->timestamp('email_verified_at')->nullable();
        $table->string('password');
        $table->rememberToken();
        $table->timestamps();
    });
}

function parity_migrate($app, string $path): void
{
    $app['migration.repository']->createRepository();
    $app['migrator']->run([$path]);
}

// Columns, indexes and foreign keys of a table, as MySQL reports them.
function parity_describe(string $table): array
{
    $columns = DB::select(
        'SELECT column_name, column_type, is_nullable, column_default, extra, character_set_name, collation_name
         FROM information_schema.columns WHERE table_schema = DATABASE() AND table_name = ? ORDER BY ordinal_position',
        [$table]
    );
    $indexes = DB::select(
        'SELECT index_name, non_unique, GROUP_CONCAT(column_name ORDER BY seq_in_index) AS columns_
         FROM information_schema.statistics WHERE table_schema = DATABASE() AND table_name = ?
         GROUP BY index_name, non_unique ORDER BY index_name',
        [$table]
    );
    $foreign = DB::select(
        'SELECT k.constraint_name, GROUP_CONCAT(k.column_name ORDER BY k.ordinal_position) AS columns_,
                k.referenced_table_name, GROUP_CONCAT(k.referenced_column_name ORDER BY k.ordinal_position) AS referenced_,
                r.update_rule, r.delete_rule
         FROM information_schema.key_column_usage k
         JOIN information_schema.referential_constraints r
           ON r.constraint_schema = k.constraint_schema AND r.constraint_name = k.constraint_name
         WHERE k.table_schema = DATABASE() AND k.table_name = ? AND k.referenced_table_name IS NOT NULL
         GROUP BY k.constraint_name, k.referenced_table_name, r.update_rule, r.delete_rule ORDER BY k.constraint_name',
        [$table]
    );

    return [
        'columns' => array_map(fn ($c) => [
            'name'      => $c->column_name ?? $c->COLUMN_NAME,
            'type'      => $c->column_type ?? $c->COLUMN_TYPE,
            'nullable'  => ($c->is_nullable ?? $c->IS_NULLABLE) === 'YES',
            'default'   => $c->column_default ?? $c->COLUMN_DEFAULT,
            'extra'     => $c->extra ?? $c->EXTRA,
            'collation' => $c->collation_name ?? $c->COLLATION_NAME,
        ], $columns),
        'indexes' => array_map(fn ($i) => [
            'name'    => $i->index_name ?? $i->INDEX_NAME,
            'unique'  => ($i->non_unique ?? $i->NON_UNIQUE) == 0,
            'columns' => explode(',', $i->columns_),
        ], $indexes),
        'foreign_keys' => array_map(fn ($f) => [
            'name'       => $f->constraint_name ?? $f->CONSTRAINT_NAME,
            'columns'    => explode(',', $f->columns_),
            'references' => ($f->referenced_table_name ?? $f->REFERENCED_TABLE_NAME) . '(' . $f->referenced_ . ')',
            'on_update'  => $f->update_rule ?? $f->UPDATE_RULE,
            'on_delete'  => $f->delete_rule ?? $f->DELETE_RULE,
        ], $foreign),
        'create' => array_values((array) DB::selectOne("SHOW CREATE TABLE `$table`"))[1],
    ];
}

// The app-side classes an application gets from `php artisan make:csgtcancerbero`.
function parity_define_app_models(): void
{
    if (class_exists('App\Models\User', false)) {
        return;
    }

    eval('namespace App\Models;
        class RoleModulePermission extends \Csgt\Cancerbero\Models\RoleModulePermission {}
        class User extends \Illuminate\Foundation\Auth\User {
            protected $table = "users";
            protected $guarded = ["id"];
            public function roleIds() {
                return \Illuminate\Support\Facades\DB::table("user_roles")->where("user_id", $this->id)->pluck("role_id")->toArray();
            }
        }');
}

// Roles 1 (god, no grants), 2 (users index and create), 3 (sales index); users by name.
function parity_seed_access(): array
{
    $now = now();
    foreach ([1 => 'god', 2 => 'editor', 3 => 'reporter'] as $id => $name) {
        DB::table('roles')->insert(['id' => $id, 'name' => $name, 'description' => $name, 'created_at' => $now, 'updated_at' => $now]);
    }
    foreach ([[2, 'catalogs.users.index'], [2, 'catalogs.users.create'], [3, 'reports.sales.index']] as [$role, $name]) {
        DB::table('role_module_permissions')->insert(['role_id' => $role, 'module_permission' => $name, 'created_at' => $now, 'updated_at' => $now]);
    }

    $roles = ['nobody' => [], 'editor' => [2], 'god' => [1], 'editor_and_reporter' => [2, 3]];
    $users = [];
    foreach ($roles as $name => $roleIds) {
        $user = \App\Models\User::create(['name' => $name, 'email' => "$name@example.com", 'password' => 'x']);
        foreach ($roleIds as $roleId) {
            DB::table('user_roles')->insert(['user_id' => $user->id, 'role_id' => $roleId, 'created_at' => $now, 'updated_at' => $now]);
        }
        $users[$name] = $user;
    }

    return $users;
}

// The app-side models the csgt/ui seeders use (`php artisan make:csgtcancerbero` and make:csgtutils create them).
function parity_define_seeding_models(): void
{
    if (class_exists('App\Models\Module', false)) {
        return;
    }

    eval('namespace App\Models;
        class Module extends \Csgt\Cancerbero\Models\Module {}
        class Permission extends \Csgt\Cancerbero\Models\Permission {}
        class ModulePermission extends \Csgt\Cancerbero\Models\ModulePermission {}
        class Role extends \Csgt\Cancerbero\Models\Role {}');
    eval('namespace App\Models\Menu;
        class Menu extends \Illuminate\Database\Eloquent\Model {}');
}

// The sections of the sample application the seeder cases run: [name, description, module, menuOrder,
// icon, parentModule, permissions, menuPermission]. `0` as menuPermission means "no menu entry".
function parity_sample_sections(): array
{
    $all    = \Csgt\Cancerbero\CsgtModule::ALL;
    $index  = \Csgt\Cancerbero\CsgtModule::INDEX;
    $report = \Csgt\Cancerbero\CsgtModule::REPORT;

    return [
        ['Inicio', 'Inicio', 'index', 1000, 'fa fa-home', null, $index, 'index'],
        ['Catálogos', '', 'catalogs', 2000, 'fa fa-book', null, [], 'index'],
        ['Usuarios', 'Catálogos - Usuarios', 'catalogs.users', 100, 'fa fa-users', 'catalogs', $all, 'index'],
        ['Roles', 'Catálogos - Roles', 'catalogs.roles', 200, 'fa fa-key', 'catalogs', $all, 'index'],
        ['Reportes', '', 'reports', 3000, 'fa fa-chart-bar', null, [], 'index'],
        ['Ventas', 'Reportes - Ventas', 'reports.sales', 100, 'fa fa-money-bill', 'reports', $report, 'index'],
        ['Exportar', 'Reportes - Exportar', 'reports.export', 200, null, 'reports', ['index', 'export'], 'export'],
        ['Más', '', 'reports.more', 250, null, 'reports', [], 'index'],
        ['Historial', 'Reportes - Historial', 'reports.history', 10, 'fa fa-history', 'reports.more', $index, 'index'],
        ['Bitácora', 'Bitácora', 'audit', 4000, null, null, $index, 0],
    ];
}

// Defines `Database\Seeders\Sections` (what the app writes from Sections.stub) and loads the
// unmodified seeders and `Csgt\Utils\Menu` from parity/upstream.
function parity_load_upstream(array $sections): void
{
    if (!class_exists('Database\Seeders\Sections', false)) {
        eval('namespace Database\Seeders;
            use Csgt\Cancerbero\CsgtModule;
            class Sections {
                public static $data = [];
                public function get() {
                    return collect(array_map(fn ($s) => new CsgtModule(...$s), self::$data));
                }
            }');

        foreach (['DatabaseSeeder', 'GodSeeder', 'MenuSeeder', 'ModulePermissionsSeeder', 'ModulesSeeder', 'PermissionsSeeder'] as $seeder) {
            require __DIR__ . "/upstream/seeders/{$seeder}.stub";
        }
        require __DIR__ . '/upstream/utils/Menu.php';
    }

    \Database\Seeders\Sections::$data = $sections;
}

function parity_run_seeder(string $class, $app): void
{
    (new $class)->setContainer($app)->__invoke();
}

// A table's rows without the timestamps (they are `now()`), `created_at`/`updated_at` reported as set or not.
function parity_rows(string $table, string ...$orderBy): array
{
    $query = DB::table($table);
    foreach ($orderBy as $column) {
        $query->orderBy($column);
    }

    $rows = $query->get()->map(function ($row) {
        $row = (array) $row;
        foreach (['created_at', 'updated_at'] as $column) {
            if (array_key_exists($column, $row)) {
                $row[$column . '_set'] = $row[$column] !== null;
                unset($row[$column]);
            }
        }

        return $row;
    })->all();

    return $rows;
}
