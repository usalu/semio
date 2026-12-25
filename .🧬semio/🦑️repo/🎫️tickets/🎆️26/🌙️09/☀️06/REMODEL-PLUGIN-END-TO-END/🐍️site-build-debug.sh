#!/bin/sh
# 🌐️ Bundles the built release component and the shell of ~/.rb/pg into one static site. Usage (repo root): sh <this file>
ticket="$(cd "$(dirname "$0")" && pwd)"
bun=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
copy="$HOME/.rb/pg"
cd "$copy" || exit 2
export LC_ALL=en_US.UTF-8 PATH="$(dirname "$bun"):$PATH" SEMIO_WORKSPACE_ROOT="$copy" BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioBuild/state
export SEMIO_PLUGIN_CATALOG="$copy/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"

export SEMIO_VITE_CACHE_DIRECTORY=/Volumes/SemioBuild/state/b/p/m/vite-static SEMIO_PLUGIN=remodel SEMIO_RENDERER=react SEMIO_STATIC_SITE=1
cd "./🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev" || exit 2
exec "$bun" --bun x vite build --configLoader native --base ./ --emptyOutDir --outDir "$ticket/🗑️generated/site-debug" --minify false --mode release --config "$copy/✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🏗️builder/🌐️vite/🟦️.ts"
