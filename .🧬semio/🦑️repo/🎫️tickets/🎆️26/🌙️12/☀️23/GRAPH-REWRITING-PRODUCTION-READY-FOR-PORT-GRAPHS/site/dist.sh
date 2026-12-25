#!/bin/sh
# 🚚️ Bundles the site into ~/.g/rewrite-dist and publishes it into a folder. Usage: dist.sh [<destination>]
. "$(dirname "$0")/env.sh"
dev='🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev'; variant='✏️s/🧑‍💻dev/🎭️variants/♻️rewriting'; out="${SITE_OUT:-$HOME/.g/rewrite-dist}"
rm -rf "$out"; export SEMIO_VITE_CACHE_DIRECTORY="$HOME/.g/rewrite-state/b/p/m/vite-static"; mkdir -p "$SEMIO_VITE_CACHE_DIRECTORY"
(cd "$copy/$dev/📦️packages/🟦️typescript" && SEMIO_PLUGIN=trinity-rewriting SEMIO_RENDERER=react bun --bun "$copy/node_modules/vite/bin/vite.js" build --config "$copy/$variant/🏗️builder/🌐️vite/🟦️.ts" --configLoader native --mode release --outDir "$out" --emptyOutDir $SITE_VITE_ARGUMENTS) || exit 1
[ -z "$1" ] || bun "$here/run-script.ts" "$dev/🌐️site" 📜️script.ts publish --build "$out" --contribution "$variant/🧬️schema/🔣️.json" --variants trinity-rewriting --destination "$1"
