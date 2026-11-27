#!/usr/bin/env bash
# Removes a user install. Keeps data unless --purge is given.
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/app.env
source "$repo/scripts/app.env"
prefix="${PREFIX:-$HOME/.local}"
data="${XDG_DATA_HOME:-$HOME/.local/share}/$APP_ID"

pkill -x "$APP_SLUG" || true
rm -f "$prefix/bin/$APP_SLUG" \
    "$prefix/share/applications/$APP_SLUG.desktop" \
    "${XDG_CONFIG_HOME:-$HOME/.config}/autostart/$APP_SLUG.desktop"
for size in 32x32 64x64 128x128 256x256 512x512; do
    rm -f "$prefix/share/icons/hicolor/$size/apps/$APP_SLUG.png"
done

if [[ "${1:-}" == "--purge" ]]; then
    rm -rf "$data"
    echo "Removed $APP_NAME and its data"
else
    echo "Removed $APP_NAME; data kept in $data"
fi
