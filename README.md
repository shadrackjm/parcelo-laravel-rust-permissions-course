# Parcelo Roles and Permissions: Laravel for Rust with Spatie

Source code for the **Code with SJM** YouTube course *Laravel Rust Roles and Permissions*.

It adds roles, permissions, permission middleware, policies and a super admin to the Parcelo parcel tracking API,
using [spatie-laravel-permission](https://crates.io/crates/spatie-laravel-permission) 0.1 on **Laravel for Rust 0.2** (beta), SQLite.

## Episodes and git tags

| # | Episode | Tag |
|---|---|---|
| 0 | The starting point: Parcelo from the Rust API course | `ep00` |
| 1 | Install the package, migration and provider | `ep01` |
| 2 | Create roles and permissions (`roles:sync`) | `ep02` |
| 3 | Assign roles to users, `/api/me` | `ep03` |
| 4 | Protect routes with permission middleware | `ep04` |
| 5 | Policies and the super admin | `ep05` |
| 6 | Automated tests | `ep06` |
| 7 | Teams, wildcards, PHP interop, production | `ep07` (= `final`) |

Check out any tag to see the project at the end of that episode: `git checkout ep05`.
Early tags may not pass `cargo test`; the tests are finished at `ep06`.

## Roles

| Role | Permissions |
| --- | --- |
| sender | create parcels |
| courier | add tracking events |
| admin | create parcels, add tracking events, view all parcels, delete parcels |
| super admin | everything (registrar `before` callback) |

## Run it
```powershell
cp .env.example .env          # then set APP_KEY with: laravel key:generate
laravel migrate
laravel roles:sync            # required: creates the roles. Run it after every migrate and on every deploy.
laravel serve --port 8030
laravel permission:assign-role admin 1 web    # make user 1 an admin
```

## Run the tests
Copy `.env.testing.example` to `.env.testing` and set `DATABASE_URL` to a **full path with the drive letter** on Windows, then:
```powershell
cargo test
```
