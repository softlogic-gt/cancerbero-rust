# csgt-cancerbero

Role-based access control for CSGT apps: modules, permissions, roles and a route permission middleware.

Port of [`csgt/cancerbero`](https://github.com/csgt/cancerbero) `v8.1.0` to [Laravel for Rust](https://laravel.com/rust). It works on its own and composes with the other `csgt-*` packages.

## Installation

```toml
[dependencies]
csgt-cancerbero = { git = "https://github.com/softlogic-gt/cancerbero-rust", tag = "v0.3.0" }
```

The default feature `mysql` enables the `laravel-rust` MySQL driver. On another driver, use `default-features = false` and enable that driver on `laravel-rust` in your app.

## Usage

See [docs/](docs/README.md). Coming from the PHP package? [docs/parity.md](docs/parity.md) maps every PHP feature to its Rust counterpart.

## Development

See [AGENTS.md](AGENTS.md). It is written for coding agents and is the shortest complete guide for people too.
