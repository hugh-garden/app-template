#!/usr/bin/env bash
# Turns this template into a new app, in place.
# Usage: scripts/new-app.sh <slug> "<Product Name>" [identifier]
set -euo pipefail

usage() {
    echo "usage: $0 <slug> \"<Product Name>\" [identifier]" >&2
    echo "  slug: lowercase, e.g. disk-watch; identifier defaults to dev.<slug>.app" >&2
    exit 2
}

[[ $# -ge 2 && $# -le 3 ]] || usage
slug="$1"
name="$2"
id="${3:-dev.${slug//-/}.app}"
[[ "$slug" =~ ^[a-z][a-z0-9]*(-[a-z0-9]+)*$ ]] || { echo "bad slug: $slug" >&2; usage; }
[[ "$id" =~ ^[a-z][a-z0-9]*(\.[a-z][a-z0-9-]*)+$ ]] || { echo "bad identifier: $id" >&2; usage; }
[[ "$name" != *[\|\&\\]* ]] || { echo "name can't contain | & or \\" >&2; usage; }
crate="${slug//-/_}"

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo"
grep -q '^APP_SLUG=app-template$' scripts/app.env || { echo "already renamed" >&2; exit 1; }

mapfile -t files < <(grep -rlI \
    --exclude-dir={.git,target} \
    -e app_template -e "App Template" -e dev.apptemplate.app -e app-template .)
for f in "${files[@]}"; do
    [[ "$f" == ./scripts/new-app.sh ]] && continue
    # app_template is the crate name in Rust paths, e.g. app_template_core
    sed -i \
        -e "s|app_template|$crate|g" \
        -e "s|App Template|$name|g" \
        -e "s|dev\.apptemplate\.app|$id|g" \
        -e "s|app-template|$slug|g" \
        "$f"
done

rm -f docs/new-app.md scripts/new-app.sh
echo "Renamed to $name ($slug, $id). Next:"
echo "  scripts/check.sh"
echo "  replace assets/icon.svg, then: scripts/icons.sh"
