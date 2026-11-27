# Architecture

## Data flow

```
crates/probe     reads /proc/loadavg
      │
crates/core      worker thread ── Sampler ──► db (SQLite, WAL)
      │               │ on_sample
      │               ▼
      │          async channel ─────────────┐
      │                                     ▼
app              Workspace (state.rs) ◄── actions/ ◄── clicks
                       │
                       └──► views/ draw it from current state
```

`Workspace` in `app/src/state.rs` is the only state. Actions change it and call `reload` or `cx.notify()`, and GPUI redraws. Reads are local SQLite calls, quick enough for the UI thread. Background work runs on the worker thread, and anything slow the window starts (an export) goes to `cx.background_executor()`.

## Crates

| Path            | Role                                                                                        |
| --------------- | ------------------------------------------------------------------------------------------- |
| `crates/probe/` | Example domain library: reads load averages. No other I/O.                                  |
| `crates/core/`  | Database, settings, the background worker, CSV export and `Service`.                        |
| `app/`          | The window: state, actions, views and theme, on GPUI with gpui-component.                   |

### `crates/core/src`

| Module         | Role                                                                                                                   |
| -------------- | ---------------------------------------------------------------------------------------------------------------------- |
| `service.rs`   | Opens the database, starts the sampler and exposes every operation the app needs. Cheap to clone.                      |
| `api.rs`       | The types the app shows: `Sample`, `Settings`.                                                                         |
| `db.rs`, `db/` | `Db` wraps one connection. One file per table, plus `migrations.rs` and `tests.rs`. `SharedDb` is the mutex around it. |
| `worker.rs`    | Generic background thread: tick, sleep, apply new config, shut down. A panicking tick is logged and the next one runs. |
| `sampler.rs`   | The example `Job`: records a sample, prunes old rows, tells the listener.                                              |
| `export.rs`    | Writes samples as CSV.                                                                                                 |
| `settings.rs`  | Validation for `Settings`.                                                                                             |
| `error.rs`     | One `Error` enum. `Invalid` carries a message the user can act on.                                                     |

### `app/src`

| Path            | Role                                                                                               |
| --------------- | -------------------------------------------------------------------------------------------------- |
| `main.rs`       | Starts `Service`, loads fonts, opens the window and mounts `Workspace` in gpui-component's `Root`. |
| `state.rs`      | `Workspace`: routes, tabs, samples, settings, and the task that receives live samples.             |
| `actions/`      | `nav.rs` for tabs, `data.rs` for samples and export, `settings.rs` for settings rows.              |
| `views/`        | `workspace.rs` lays out the panels and status bar. One file per panel or page.                     |
| `ui/`           | Pieces used in more than one view: buttons and text roles.                                         |
| `logic/`        | Pure functions with tests: formatting, and the presets the settings steppers move through.         |
| `theme.rs`      | Every colour, size and weight, for dark and light. Views use these constants only.                 |
| `fonts.rs`      | Geist and JetBrains Mono, embedded from `assets/fonts`.                                            |
| `autostart.rs`  | Launch on login through `~/.config/autostart/<slug>.desktop`.                                      |
| `tests/copy.rs` | Fails on dashes and stock AI words in source.                                                      |

Rules the code follows:

- Logic that doesn't need a window goes in `crates/`, or in `app/src/logic/` when it's about display. Views only draw.
- Views take `&Workspace` and `&mut Context<Workspace>` and attach handlers with `cx.listener`. A handler calls one method in `actions/`.
- Every timestamp is unix seconds in UTC until it's displayed.
- Migrations are append-only. Never edit a shipped entry in `MIGRATIONS`; add a new one.
- The database refuses to open if its schema is newer than the app, so downgrading can't corrupt data.
- Settings are one JSON row with `#[serde(default)]`, so adding a field needs no migration.
- Clippy runs with `pedantic` plus `unwrap_used` and `expect_used`. Tests may unwrap.

## GPUI notes

gpui-component 0.11 is built on a pinned GPUI snapshot, published as `gpui-pre`. `app/Cargo.toml` renames it to `gpui`, and `gpui-kit` supplies the platform layer through `gpui_kit::application()`. Upgrade all three together.

There's no tray. GPUI has no tray API, and a tray on Linux would need a separate crate speaking StatusNotifierItem over D-Bus.

## Recipes

### Add an operation

1. Add a `Db` method in `crates/core/src/db/<table>.rs` with a test in `db/tests.rs`.
2. Expose it on `Service`.
3. Add a method in `app/src/actions/` that calls it through `self.done(...)`, which reloads on success and shows the error otherwise.

### Add a setting

Add the field and its default to `Settings` in `api.rs` and a check in `settings.rs`, then a row in `views/settings.rs`. For a number, add presets in `logic/steps.rs` and use the stepper.

### Add a table

Append a migration, add `db/<table>.rs`, and add tests. `PRAGMA foreign_keys` is on.

### Add a page

Add a variant to `Route` and `Route::ALL` in `state.rs`, a match arm in `views/workspace.rs`, and a file in `views/`. It appears in the left panel and opens as a tab through `Workspace::go`.

### Push updates from a background thread

Give the worker a callback that sends on an `async_channel`, and receive in a `cx.spawn` task as `state.rs` does for samples. Don't poll.

## Replacing the example

The load sampler touches these files. Delete or rewrite them for your feature:

- `crates/probe/` (rename the crate and update both `Cargo.toml` files)
- `crates/core/src/sampler.rs`, `db/samples.rs`, `export.rs`, and the sample methods on `Service`
- `Sample` and the sampler fields of `Settings` in `api.rs`
- The `samples` table in the first migration. Editing a migration is fine until the first release.
- `app/src/views/overview.rs`, the Sampling and Data sections of `views/settings.rs`, `actions/data.rs`, `logic/steps.rs`
- The sample channel in `main.rs` and `state.rs`, and the status bar text

Keep `worker.rs` if your app does periodic background work. Otherwise remove it and the sampler from `Service`.
