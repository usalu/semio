#!/bin/sh
# 🌐️ Renders the plugin catalog, publishes the playground session and bundles the component and shell of the build copy into one static site. Usage (repo root): sh <this file> [release|prototype]
live="$PWD"; copy="$HOME/.rb/shooting"; mode="${1:-release}"
ticket="$(cd "$(dirname "$0")" && pwd)"
bun="$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
grep -q SEMIO_SITE_PACKED "$copy/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🔌️components/🟦️.ts" || python3 -I "$ticket/../../☀️06/REMODEL-PLUGIN-END-TO-END/🐍️site-build-pg.py" "$copy" || exit 3
python3 -I "$ticket/site-unused.py" "$copy" || exit 3
export LC_ALL=en_US.UTF-8 PATH="$(dirname "$bun"):$PATH" SEMIO_WORKSPACE_ROOT="$copy" BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_LANGUAGE=en SEMIO_BUILD_MODE="$mode"
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY="$live/.cache"
export SEMIO_PLUGIN_CATALOG="$copy/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated" SEMIO_VITE_CACHE_DIRECTORY="$live/.cache/b/p/m/vite-shooting-site" SEMIO_PLUGIN=shooting SEMIO_RENDERER=react SEMIO_STATIC_SITE=1 SEMIO_SITE_PACKED=1
unset S_HUB_URL S_DATA_DIR
cd "$copy" || exit 2
"$bun" "$ticket/site-catalog.mjs" || exit 4
"$bun" "$ticket/site-stage.ts" session shooting || exit 5
cd "$copy/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev" || exit 2
"$bun" --bun x vite build --configLoader native --base / --emptyOutDir --outDir "$ticket/🗑️generated/site" --mode "$mode" --config "$copy/✏️s/🧑‍💻dev/🎭️variants/🎥️shooting/🏗️builder/🌐️vite/🟦️.ts" || exit 6
"$bun" "$ticket/site-pack.ts" "$copy" "$ticket/🗑️generated/site" || exit 7
exec "$bun" "$ticket/site-page.ts" "$copy" "$ticket/🗑️generated/site"
