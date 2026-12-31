#!/bin/sh
# 🌐️ Bundles the built release component and the shell of ~/.rb/pg into one static site. Usage (repo root): sh <this file>
ticket="$(cd "$(dirname "$0")" && pwd)"
copy="${SEMIO_PLAYGROUND_COPY:-$HOME/.rb/pg}"
dev="$copy/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev"
export LC_ALL=en_US.UTF-8 BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioBuild/state
export SEMIO_PLUGIN_CATALOG="$copy/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"

export SEMIO_VITE_CACHE_DIRECTORY=/Volumes/SemioBuild/state/b/p/m/vite-static SEMIO_PLUGIN=remodel SEMIO_RENDERER=react SEMIO_STATIC_SITE=1
config="$copy/✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🏗️builder/🌐️vite/🟦️.ts"
if [ "${SEMIO_REMODEL_OPENING_PROGRESS:-0}" = 1 ] || [ "${SEMIO_REMODEL_EXPLICIT_IMPORT_PROGRESS:-0}" = 1 ]; then
    config="$ticket/📜️vite-opening-progress-config.mjs"
fi
config="${SEMIO_REMODEL_VITE_CONFIG:-$config}"
set -- build --configLoader native --base ./ --emptyOutDir --outDir "${SEMIO_REMODEL_SITE_OUTPUT:-$ticket/🗑️generated/site}" --mode release --config "$config"
if [ "${SEMIO_REMODEL_LOCAL_VITE:-0}" = 1 ]; then
    exec repo tools exec --light --cwd="$dev" bun -- --smol "$copy/node_modules/vite/bin/vite.js" "$@"
fi
exec repo tools exec --cwd="$dev" bun -- --bun x vite "$@"
