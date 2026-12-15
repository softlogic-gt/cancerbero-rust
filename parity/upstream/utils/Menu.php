<?php

namespace Csgt\Utils;

use Request;
use Illuminate\Support\Collection;
use Csgt\Menu\Menu as MenuC;
use App\Models\Menu\Menu as MMenu;

class Menu
{
    protected static $parents = [];
    protected static $menuRoutes = [];

    public static function getParents($aRoute)
    {
        if (! empty(self::$parents[$aRoute])) {
            self::$menuRoutes[] = self::$parents[$aRoute];
            self::getParents(self::$parents[$aRoute]);
        }
    }

    public static function menuForRole()
    {
        // These accumulate across calls. Under a long-lived worker (Octane,
        // RoadRunner, queue workers) the class is not re-created between
        // requests, so without this reset one user's menu leaks into the next.
        self::$parents    = [];
        self::$menuRoutes = [];

        $userRoles = auth()->user()->roleIds();

        $menus = MMenu::select('parent_route', 'route')->get();
        //Guardamos un array de parents para solo abrir el dataset una vez
        foreach ($menus as $menu) {
            self::$parents[$menu->route] = $menu->parent_route;
        }

        //Buscamos todos los permisos (sin parents) y agregamos los parents
        $permissions = MMenu::select('menus.route', 'menus.parent_route', 'menus.has_children')
            ->leftJoin('role_module_permissions AS rmp', 'rmp.module_permission', '=', 'menus.route')
            ->whereIn('rmp.role_id', $userRoles)
            ->get();

        foreach ($permissions as $menu) {
            self::$menuRoutes[] = $menu->route;
            if ($menu->parent_route) {
                self::$menuRoutes[] = $menu->parent_route;
                self::getParents($menu->parent_route);
            }
        }

        //Ahora que ya tenemos todos los menuRoutes que necesitamos, hacemos de nuevo el select IN
        $permissions = MMenu::query()
            ->whereIn('route', self::$menuRoutes)
            ->orderBy('parent_route')
            ->orderBy('order')
            ->get()
            ->map(function ($menu) {
                return [
                    'name' => $menu->name,
                    'route' => $menu->route,
                    'icon' => $menu->icon,
                    'parent_route' => $menu->parent_route,
                    'has_children' => $menu->has_children,
                ];
            });

        return collect($permissions->unique());
    }

    public static function menu($cachePrefix = 'menu-collection-')
    {
        $menu = '';
        if (auth()->check()) {
            $id = auth()->id();

            $collection = collect(cache()->rememberForever($cachePrefix . 'v2-' . $id, function () {
                return self::menuForRole()->toArray();
            }));

            $route = Request::route()->getName();
            $route = substr($route, 0, strrpos($route, '.')) . '.index';
            session()->put('menu-selected', $route);

            $mc = new MenuC();
            $menu = $mc->getMenu($collection);
        }

        return $menu;
    }

    /**
     * Menu tree for <csgt-layout :menu="...">: [{label, icon, url, active, children}].
     * Leaves carry their url; the leaf matching the current route (same rule as menu()) and
     * its ancestors are marked active.
     */
    public static function nodes(): array
    {
        if (! auth()->check()) {
            return [];
        }

        $collection = collect(cache()->rememberForever('menu-collection-v2-' . auth()->id(), function () {
            return self::menuForRole()->toArray();
        }));

        $route    = (string) optional(Request::route())->getName();
        $position = strrpos($route, '.');
        $selected = $position === false ? null : substr($route, 0, $position) . '.index';

        return self::tree($collection, $selected);
    }

    public static function tree(Collection $items, ?string $selected, ?string $parent = null): array
    {
        return $items->where('parent_route', $parent)->map(function ($item) use ($items, $selected) {
            $children = self::tree($items, $selected, $item['route']);
            $isBranch = ! empty($item['has_children']);

            return [
                'label'    => __($item['name']),
                'icon'     => (string) ($item['icon'] ?? ''),
                'url'      => $isBranch ? null : route($item['route']),
                'active'   => $isBranch
                    ? in_array(true, array_column($children, 'active'), true)
                    : $item['route'] === $selected,
                'children' => $children,
            ];
        })->values()->all();
    }

    public static function json()
    {
        $menu = '';
        if (auth()->check()) {
            $id = auth()->id();

            $collection = collect(cache()->rememberForever('menu-collection-v2-' . $id, function () {
                return self::menuForRole()->toArray();
            }));

            // return json_encode($collection, JSON_PRETTY_PRINT);
            $menu = self::children($collection, null);
        }

        $menu = [
            [
                "title" => "",
                "nodes" => $menu,
            ],
            [
                "title" => "USUARIO",
                "nodes" => [
                    ['id' => 998, 'label' => 'Perfil', 'icon' => 'fa fa-user', 'url' => '/profile', 'children' => []],
                    ['id' => 999, 'label' => 'Cerrar sesión', 'icon' => 'fa fa-sign-out-alt', 'url' => '/logout', 'children' => []],
                ],
            ],
        ];

        return json_encode($menu, JSON_PRETTY_PRINT);
    }

    private static function children($nodes, $parent)
    {
        return $nodes->where('parent_route', $parent)->map(function ($m, $key) use ($nodes) {
            return [
                'id' => $key,
                'label' => $m['name'],
                'icon' => $m['icon'],
                'url' => $m['has_children'] ? null : route($m['route']),
                'children' => self::children($nodes, $m['route'])->values(),
            ];
        });
    }

}
