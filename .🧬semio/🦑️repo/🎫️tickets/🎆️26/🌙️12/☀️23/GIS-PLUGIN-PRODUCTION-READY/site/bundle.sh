#!/bin/sh
# 🌐️ Bundles the map and the terrain of the frozen copy into the static site and checks it. Needs the materialized components, engines, fonts and sessions. Usage: bundle.sh [<target folder>]
here="$(cd "$(dirname "$0")" && pwd)"
. "$here/env.sh"
export SEMIO_VITE_CACHE_DIRECTORY="$SEMIO_MACHINE_STATE_DIRECTORY/b/p/m/vite-static" SEMIO_RENDERER=react SEMIO_STATIC_SITE=1 SEMIO_ASSET_SERVE_MODE=bundle
cd "$copy/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev" || exit 2
for row in gis2d:🗺️map gis3d:🏔️terrain; do
  SEMIO_PLUGIN="${row%%:*}" "$bun" --bun x vite build --configLoader native --base / --emptyOutDir --outDir "$here/🗑️generated/site-${row%%:*}" --mode release --config "$copy/✏️s/🧑‍💻dev/🎭️variants/🌍️gis/🏗️builder/🌐️vite/${row#*:}.ts" || exit 4
  (cd "$copy" && "$bun" "$here/runtime-assets.ts" "$here/🗑️generated/site-${row%%:*}") || exit 5
done
python3 -I "$here/assemble.py" "$here/🗑️generated/site-gis2d" "$here/🗑️generated/site-gis3d" "${1:-$here/🗑️generated/site}"
