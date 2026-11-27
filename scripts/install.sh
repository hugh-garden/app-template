#!/usr/bin/env bash
# Builds the app and installs it for the current user, no root needed.
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/app.env
source "$repo/scripts/app.env"
prefix="${PREFIX:-$HOME/.local}"
bin="$prefix/bin/$APP_SLUG"
icons="$prefix/share/icons/hicolor"
apps="$prefix/share/applications"

cd "$repo"
if [[ "${1:-}" != "--no-build" ]]; then
    cargo build --release -p "$APP_SLUG"
fi

# rename, so a running copy keeps its old inode
install -Dm755 "target/release/$APP_SLUG" "$bin.new"
mv -f "$bin.new" "$bin"

declare -A sizes=(
    [32x32]=32x32.png
    [64x64]=64x64.png
    [128x128]=128x128.png
    [256x256]=128x128@2x.png
    [512x512]=icon.png
)
for size in "${!sizes[@]}"; do
    install -Dm644 "assets/icons/${sizes[$size]}" "$icons/$size/apps/$APP_SLUG.png"
done

install -d "$apps"
sed -e "s|@EXEC@|$bin|" -e "s|@NAME@|$APP_NAME|g" -e "s|@SLUG@|$APP_SLUG|g" \
    packaging/linux/app.desktop.in > "$apps/$APP_SLUG.desktop"

command -v update-desktop-database >/dev/null && update-desktop-database -q "$apps" || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t "$icons" || true

echo "Installed $bin"
