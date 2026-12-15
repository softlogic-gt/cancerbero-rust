# 0007. The initial god user comes from `.env`, with a generated password

- Status: accepted
- Date: 2026-12-15

## Context

PHP's `InitialSeeder` creates `cs@cs.com.gt` with a bcrypt hash written in the stub. Every application seeded from that stub has the same god credential, and anyone who has seen one of them (or the stub) can log in to all of them. The user decided the replacement (phase 3c).

## Decision

- Three variables: `CSGT_GOD_ENABLED` (default `true`), `CSGT_GOD_EMAIL` (default `sl@<project>.com.gt`, the slug of `APP_NAME`: lowercase, spaces as `-`; `Mi Proyecto` gives `sl@mi-proyecto.com.gt`) and `CSGT_GOD_PASSWORD` (required while enabled). Read by `GodConfig`, which has a `Debug` that hides the password.
- `csgt:god --init` writes them into `.env` when `CSGT_GOD_PASSWORD` is missing or empty: a 32-character alphanumeric password (URL-safe) from `laravel::str::random`, which uses the operating system's random source. It adds the other two variables only if absent, edits no other line, never replaces a password unless `--rotate` is passed, and prints where it wrote, not the password. The `csgt-utils` app template will call it while setting up a project (phase 8).
- `seed::god_user()` is the idempotent counterpart of `InitialSeeder`: roles 1 `Backdoor` and 2 `User` (inserted only when missing, so names an application changed stay), the user (name `APP_NAME`; the password hashed with bcrypt, hashed again only when `hash::check` says the stored one no longer matches), its `user_roles` row for the god role, and the god grants of `seed::god`. It refuses, before writing, when enabled with a missing or shorter than 16 characters password; the message does not repeat the value.
- `CSGT_GOD_ENABLED=false` makes the seeder set `users.active = 0`. `god::is_active(user_id)` reads it. **Requirement for csgt-auth (phase 5):** login rejects inactive users (see `tasks/carry-over.md`).
- Disabled and no user yet: the account is created with a hash of a random string nobody sees.

## Why the plain password lives in `.env`

The user accepted it: the password is generated once, exists only in that machine's `.env` (which is git-ignored and already holds `APP_KEY` and the database password, so whoever can read it has more than the god login), and the database holds only the hash. The threat removed is the shared hard-coded credential: no two applications share one, and nothing in a repository reveals it. The threat left is a leaked `.env`; rotate with `csgt:god --rotate` and re-run the seeder.

## Consequences

- Password reset mail goes to the god address, which may not exist as a mailbox; that is acceptable for this account.
- Tests generate their own password at run time; no password is in a fixture or in the repository.
- `god_user` writes with raw SQL on `users` (`name`, `email`, `password`, `active`, timestamps): the package does not know the application's `User` model.
