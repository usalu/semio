#!/bin/zsh
# 📄️ Serves the page that lowpoly-serve.sh prepared in ~/.lp/src, in the foreground. It reads nothing below Documents, so the preview launcher of the desktop app may run its installed copy ~/.lp/page.sh. Usage: page.sh   Env: PORT=6078
served=$HOME/.lp/src; port=${PORT:-6078}; data=$HOME/.lp/data; cache="$served/.cache/b/p/m/vite/state/lowpoly-react-prototype"; mkdir -p "$data" "$cache"
bun=$(ls -t "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
cd "$served/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript" || exit 2
echo "$(date +%T) serve http://localhost:$port/ from $served"
SEMIO_PLUGIN_CATALOG="$served/.cache/b/p/m/browser/prototype/sessions/lowpoly" SEMIO_PLUGIN=lowpoly SEMIO_RENDERER=react SEMIO_BUILD_MODE=prototype SEMIO_BRAND= VITE_SEMIO_PLUGIN=lowpoly VITE_SEMIO_RENDERER=react VITE_SEMIO_APP_ID= \
S_OS_PORT=$port S_LOCAL_ONLY=1 S_HUB_URL= SEMIO_VITE_HMR=0 S_DATA_DIR="$data" SEMIO_VITE_CACHE_DIRECTORY="$cache" \
  exec "$bun" "$served/node_modules/vite/bin/vite.js" --mode prototype --config "$served/✏️s/🧑‍💻dev/🎭️variants/💠️lowpoly/🏗️builder/🌐️vite/🟦️.ts" --configLoader native --port "$port" --strictPort
