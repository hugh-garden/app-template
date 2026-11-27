#!/usr/bin/env bash
# Everything CI runs.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
if command -v shellcheck >/dev/null; then
    shellcheck -x scripts/*.sh
else
    echo "shellcheck not installed; skipped" >&2
fi
