#!/usr/bin/env bash
# Renders the desktop icons from one source image.
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
source="${1:-$repo/assets/icon.svg}"
out="$repo/assets/icons"

mkdir -p "$out"
for size in 32 64 128; do
    magick -background none "$source" -resize "${size}x${size}" "$out/${size}x${size}.png"
done
magick -background none "$source" -resize 256x256 "$out/128x128@2x.png"
magick -background none "$source" -resize 512x512 "$out/icon.png"
