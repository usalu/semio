#!/bin/zsh
# 🌐️ Bundles the prepared lowpoly page of ~/.lp/src into a static site and publishes it into a folder. Usage: lowpoly-site.sh [<destination>]   Default: ~/.lp/site. Env: SKIP_BUNDLE=1 (publish the last bundle)
emulate -L zsh
setopt pipefail
here=${0:A:h}; served=$HOME/.lp/src; bundle=$HOME/.lp/bundle; destination=${1:-$HOME/.lp/site}; log="$here/🗑️generated/serve"; mkdir -p "$log"
bun=$(ls -t "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
dev="$served/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev"
cd "$dev/📦️packages/🟦️typescript" || exit 2
if [ "${SKIP_BUNDLE:-0}" != 1 ]; then
  "$bun" "$here/lowpoly-assets.ts" "${here%%/.🧬semio/*}" "$served" || exit 3
  SEMIO_PLUGIN_CATALOG="$served/.cache/b/p/m/browser/prototype/sessions/lowpoly" SEMIO_PLUGIN=lowpoly SEMIO_RENDERER=react SEMIO_BUILD_MODE=prototype SEMIO_BRAND= VITE_SEMIO_PLUGIN=lowpoly VITE_SEMIO_RENDERER=react VITE_SEMIO_APP_ID= S_LOCAL_ONLY=1 S_HUB_URL= S_DATA_DIR= SEMIO_VITE_CACHE_DIRECTORY="$served/.cache/b/p/m/vite/state/lowpoly-site" \
    BUN_JSC_forceRAMSize=1200000000 RAYON_NUM_THREADS=2 TOKIO_WORKER_THREADS=2 ROLLDOWN_WORKER_THREADS=2 /usr/bin/time -l "$bun" --smol "$served/node_modules/vite/bin/vite.js" build --mode prototype --sourcemap false --minify ${MINIFY:-false} --config "$served/✏️s/🧑‍💻dev/🎭️variants/💠️lowpoly/🏗️builder/🌐️vite/🟦️.ts" --configLoader native --outDir "$bundle" --emptyOutDir > "$log/bundle.log" 2>&1 || { echo "bundle failed"; grep -v '^ *at ' "$log/bundle.log" | tail -40 | cut -c1-600; exit 3; }
  echo "bundled $(date +%T)"
fi
cd "$served" && "$bun" "$here/lowpoly-publish.ts" "$served" "$bundle" "$destination" > "$log/site.log" 2>&1 || { echo "publish failed"; tail -20 "$log/site.log" | cut -c1-600; exit 4; }
tail -1 "$log/site.log"
