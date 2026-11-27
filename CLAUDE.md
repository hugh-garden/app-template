# Working in this repo

Rust desktop app on GPUI: the window in `app/`, storage and background work in `crates/core/`, domain libraries in `crates/`. Read `docs/architecture.md` before adding an operation, setting, table or page; it has a recipe for each. Read `docs/design.md` before writing UI or any text the user will see.

## Checks

Run `scripts/check.sh` before calling work done. It runs rustfmt, clippy with `-D warnings`, every test (including the copy check in `app/tests/copy.rs`) and shellcheck. CI runs the same.

## Rules

- The app reaches data only through `Service` in `crates/core/src/service.rs`.
- Views draw and attach handlers; a handler calls one method in `app/src/actions/`. Put logic in `crates/` or `app/src/logic/`, and test it there.
- Migrations are append-only.
- No `unwrap` or `expect` outside tests. Return `Result` and use `Error::Invalid` or `Error::NotFound` for problems the user can fix.
- Timestamps are unix seconds in UTC until the moment they're displayed.
- Colours, sizes and weights come from `app/src/theme.rs` only.
- User-facing text (labels, hints, empty states, errors, model prompts) gets the same `/humanizer` pass as docs. Name things for what they are, not after the app's theme. `app/tests/copy.rs` catches dashes and stock AI words.
- Keep files short and single-purpose. Put tests beside the code (`#[cfg(test)] mod tests`, or `db/tests.rs` style when long).
- Upgrade `gpui-pre`, `gpui-component` and `gpui-kit` together; see the GPUI notes in `docs/architecture.md`.
- Don't commit unless asked.
