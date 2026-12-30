#!/bin/zsh
set -euo pipefail
ticket=${0:A:h}
root=${ticket%%/.🧬semio/*}
generated="$ticket/🗑️generated/live-vite-prototype"
mkdir -p "$generated/data" "$generated/cache" "$generated/output"
export SEMIO_PLUGIN_CATALOG="$root/.cache/b/p/m/browser/prototype/sessions/stdio-xlsx"
export SEMIO_PLUGIN=stdio-xlsx SEMIO_RENDERER=react SEMIO_BUILD_MODE=prototype SEMIO_BRAND=
export VITE_SEMIO_PLUGIN=stdio-xlsx VITE_SEMIO_RENDERER=react VITE_SEMIO_APP_ID=
export S_LOCAL_ONLY=1 S_HUB_URL= SEMIO_VITE_HMR=0 S_DATA_DIR="$generated/data" SEMIO_VITE_CACHE_DIRECTORY="$root/.cache/b/p/m/vite/state/stdio-xlsx-preview-check"
cd "$root/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript"
repo tools exec --light bun -- "$root/node_modules/vite/bin/vite.js" build --mode prototype --config "$root/✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx/🏗️builder/🌐️vite/🟦️.ts" --configLoader bundle --outDir "$generated/output" --emptyOutDir
