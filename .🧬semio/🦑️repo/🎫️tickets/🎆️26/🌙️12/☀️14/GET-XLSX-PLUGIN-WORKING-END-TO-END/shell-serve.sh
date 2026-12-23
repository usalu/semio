#!/bin/zsh
# 📱️ Serves the shell area's own copy of the XLSX pane on port 6280 from what the last boot published; publishes nothing. Usage: repo --language=en capacity run --memory=1024 -- zsh shell-serve.sh
T=${0:A:h}; R=${T%/.🧬semio/*}; W=/Users/ueli/.l/3f08/xlsx-work/shell; S=$W/run
source "$T/pane-run5.env.sh"
export SEMIO_PLUGIN_CATALOG=$R/.cache/b/p/m/browser/prototype/sessions/stdio-xlsx
cp -R "$XLSX_PANE_CATALOG/." "$S/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/" || exit 1
cache=$S/.cache/b/p/m/vite/state/stdio-xlsx-shell; mkdir -p "$W/data" "$cache"
cd "$S/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript" || exit 1
export SEMIO_PLUGIN=stdio-xlsx SEMIO_RENDERER=react SEMIO_BUILD_MODE=prototype SEMIO_BRAND= VITE_SEMIO_PLUGIN=stdio-xlsx VITE_SEMIO_RENDERER=react VITE_SEMIO_APP_ID= S_OS_PORT=6280 S_LOCAL_ONLY=1 S_HUB_URL= SEMIO_VITE_HMR=0 S_DATA_DIR="$W/data" SEMIO_VITE_CACHE_DIRECTORY="$cache"
exec "$R/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun" "$S/node_modules/vite/bin/vite.js" --mode prototype --config "$S/✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx/🏗️builder/🌐️vite/🟦️.ts" --configLoader native --host 127.0.0.1 --port 6280 --strictPort
