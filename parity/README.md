# Parity harness

Runs the PHP package at the pinned version and records what it returns, so the Rust tests can assert the same output.

- `cases/<name>.php` returns `function (Illuminate\Foundation\Application $app) { ... }`. Return anything JSON-serializable.
- `providers.php` lists the service providers to register.
- `./run.sh` (or `./run.sh <case>`) writes `fixtures/<name>.json`. Needs Docker; nothing else.
- `upstream/` holds unmodified copies of PHP files that are not in the pinned package: the `csgt/ui` seeder stubs (`upstream/ui/src/Auth/stubs/seeders/`) and `csgt/utils` `Menu.php`. Copy them again with `cp` when bumping their versions.
- Rust tests read a fixture with `common::fixture("<name>")`.

Fixtures are committed and frozen at the pinned version. Regenerate them only when bumping that version, and review the diff.
