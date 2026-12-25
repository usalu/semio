#!/bin/sh
# 🌐️ Applies the static-site patches in the build copy ~/.rb/nest and bundles the given nest variants for the domain root. Needs their components staged for release and their playground sessions published in the copy. Usage (repo root): sh <this file> ["2d 3d"]
ticket="$(cd "$(dirname "$0")" && pwd)"
remodel="$ticket/../../../🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
bun=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
copy="$HOME/.rb/nest"
variants="${1:-2d}"
python3 -I "$remodel/🐍️site-build-pg.py" "$copy" || exit 3
export LC_ALL=en_US.UTF-8 PATH="$(dirname "$bun"):$PATH" SEMIO_WORKSPACE_ROOT="$copy" BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioBuild/state
export SEMIO_PLUGIN_CATALOG="$copy/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated" SEMIO_VITE_CACHE_DIRECTORY=/Volumes/SemioBuild/state/b/p/m/vite-nest SEMIO_RENDERER=react SEMIO_STATIC_SITE=1
cd "$copy/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev" || exit 2
for variant in $variants; do
  SEMIO_PLUGIN="nest$variant" "$bun" --bun x vite build --configLoader native --base / --emptyOutDir --outDir "$ticket/🗑️generated/site-$variant" --mode release --config "$copy/✏️s/🧑‍💻dev/🎭️variants/🪺️nest/🏗️builder/🌐️vite/🟦️.ts" || exit 4
done
third=-
case "$variants" in (*3d*) third="$ticket/🗑️generated/site-3d" ;; esac
rm -rf "$ticket/🗑️generated/site"
python3 -I "$ticket/nest-release/assemble.py" "$ticket/🗑️generated/site-2d" "$third" "$ticket/🗑️generated/site"
