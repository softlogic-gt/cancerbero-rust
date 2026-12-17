# 0008. The `crud` feature answers `csgt_crud::Permissions` from the user's roles

- Status: accepted
- Date: 2026-12-17

## Context

`csgt-crud` defines the trait `Permissions` (its ADR 0004) and does not depend on this package; without a binding nothing can be created, changed or deleted. PHP's `crudPermissions` is the answer this package gave to `setPermissions`.

## Decision

- The optional feature `crud` depends on `csgt-crud` (git, `main`; a `[patch]` in the meta workspace points it at the local checkout) and on `async-trait`, which the trait's signature requires.
- `CancerberoPermissions<U>` implements `csgt_crud::Permissions`. For the module of the CRUD it returns `<module>.create`, `<module>.update`, `<module>.destroy` from the roles of the logged-in user (`Cancerbero::crud_permissions`), and everything to the [god role](0007-god-user.md). A guest gets nothing.
- The god rule lives here, not in `Cancerbero::crud_permissions`, which stays equal to PHP (parity fixtures); the middleware does not treat god specially either.
- The app binds it with `app.singleton_as(async |_| Ok(Arc::new(CancerberoPermissions::<User>::new()) as Arc<dyn Permissions>))` after `CrudServiceProvider`.
- `csgt-crud` needed no change: the trait already gets the request and the module name.

## Consequences

- With the feature off the crate does not know `csgt-crud`; with it on, the crates must agree on the `csgt-crud` version.
- The module name `csgt-crud` derives from the handler path is the one this package uses for permission names, so `catalogs::clients::*` handlers are governed by `catalogs.clients.*`.
- crud-rust `main` is empty until its first PR is merged, so building with `--features crud` against git alone fails until then; the meta workspace `[patch]` works around it.
