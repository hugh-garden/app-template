# App Template

A Linux desktop app that samples system load in the background, stores it in SQLite and shows it in a window with Zed-style panels: a list on the left, tabs in the centre and a status bar along the bottom.

This repository is also a template. The load sampler is a small example feature that runs through every layer. To start a new app from it, see [docs/new-app.md](docs/new-app.md).

## Stack

Rust throughout. The window is built with [GPUI](https://gpui.rs), the UI framework from the Zed editor, plus [gpui-component](https://github.com/longbridge/gpui-kit) for text input and resizable panels. GPUI draws its own text and handles fractional display scaling, so text stays sharp at 125% where a webview blurs. A worker thread writes to SQLite in WAL mode and hands each new sample to the window over a channel.

## Layout

| Path                     | Contents                                                                         |
| ------------------------ | -------------------------------------------------------------------------------- |
| `app/`                   | The window: state, actions, views and theme.                                     |
| `crates/core/`           | Database, settings, the background worker and `Service`, which the app calls.   |
| `crates/probe/`          | Domain library with no I/O beyond `/proc`. Fast to build and test.              |
| `assets/`                | Icon source, rendered icons and the bundled fonts with their licences.           |
| `scripts/`, `packaging/` | Checks, install, uninstall, rename and icon scripts, plus the desktop entry.     |
| `docs/`                  | Architecture notes, design principles and the new-app guide.                     |

[docs/architecture.md](docs/architecture.md) covers the data flow and how to add an operation, setting, table or page. [docs/design.md](docs/design.md) covers how the app should read and behave, including the rules for user-facing text. [docs/design/](docs/design/) explains how to choose a layout, describes the look the template ships with, and has GPUI code for patterns worth copying.

## Development

You need Rust and the libraries GPUI links against. On Arch:

```sh
sudo pacman -S --needed rust vulkan-icd-loader libxkbcommon-x11 wayland fontconfig
```

```sh
cargo run -p app-template          # the app
scripts/check.sh                   # everything CI runs
cargo run -p probe --example sample
```

## Install

```sh
scripts/install.sh
```

This builds a release binary into `~/.local/bin` and adds icons and a desktop entry, so the app appears in the app menu. Root isn't needed. To update, pull, rerun the script, then close the app and open it again. `scripts/uninstall.sh` removes the app and keeps its data, and `--purge` deletes the data as well.

Data lives in `~/.local/share/dev.apptemplate.app/`.

Sampling runs while the window is open. There's no tray icon, so closing the window stops it.
