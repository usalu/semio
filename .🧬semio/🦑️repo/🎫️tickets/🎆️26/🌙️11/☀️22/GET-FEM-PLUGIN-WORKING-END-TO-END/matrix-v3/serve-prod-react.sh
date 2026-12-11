#!/usr/bin/env bash
# Serves the FEM editor in vite DEV mode (on-demand TS, no minify) with PRODUCTION React next to the matrix servers: 2D on 6090, 3D on 6091.
# NODE_ENV=production makes vite optimize react/react-dom/r3f from their production builds, compile JSX without jsxDEV and skip react-refresh; framework code reads neither NODE_ENV nor import.meta.env.DEV.
# Usage: serve-prod-react.sh start|stop|check [2d|3d]. `stop` only kills the pid this script recorded.
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
G="$HERE/../🗑️generated/rr"; R=/c/semio; mkdir -p "$G"
VITE=$(for d in $(ls -dt "$R"/.cache/b/d/m/j/*/); do [ -f "$d/node_modules/vite/dist/client/client.mjs" ] && [ -d "$d/node_modules/react" ] && { echo "$d/node_modules/vite/bin/vite.js"; break; }; done)
v=fem${2:-3d}; port=6091; [ "$v" = fem2d ] && port=6090
case "$1" in
start)
  cd "$R" || exit 2
  export NODE_ENV=production SEMIO_PLUGIN=$v SEMIO_RENDERER=react SEMIO_BUILD_MODE=prototype VITE_SEMIO_PLUGIN=$v VITE_SEMIO_RENDERER=react
  export VITE_SEMIO_APP_ID="s.fem.$v@1/*#editor" SEMIO_VITE_HMR=0 S_OS_PORT=$port S_HUB_URL= SEMIO_BRAND=
  export SEMIO_VITE_CACHE_DIRECTORY="C:\semio\.cache\b\p\m\vite\prototype\native-$v-prodreact"
  nohup bun "$VITE" --mode prototype --config "$R/✏️s/🧑‍💻dev/🎭️variants/🏗️fem/🏗️builder/🌐️vite/🟦️.ts" --configLoader native --host 127.0.0.1 --port $port --strictPort --clearScreen false > "$G/prodreact-$v.log" 2>&1 &
  echo $! > "$G/prodreact-$v.pid"; echo "$v starting on $port pid $(cat "$G/prodreact-$v.pid")" ;;
stop) pid=$(cat "$G/prodreact-$v.pid" 2>/dev/null) && kill "$pid" && rm -f "$G/prodreact-$v.pid" && echo "stopped $pid" ;;
check) curl -s -m 5 -o /dev/null -w "html %{http_code} %{size_download}\n" "http://127.0.0.1:$port/" ;;
*) echo "usage: $0 start|stop|check [2d|3d]"; exit 2 ;;
esac
