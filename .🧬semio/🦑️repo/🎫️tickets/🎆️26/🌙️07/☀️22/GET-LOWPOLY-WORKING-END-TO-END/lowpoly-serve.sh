#!/bin/zsh
# 🚀 Publishes the built lowpoly component and serves the React playground (variant lowpoly) on port 6078 in the foreground, without any Cargo. Refuses when the port is taken. Usage: zsh lowpoly-serve.sh   Env: PORT=6078, LOWPOLY_WASM=<component.wasm>, PUBLISH=1 (publish even if unchanged), SUPPORT=1 (republish the shared preview2 and shard files), SOURCE=frozen|live (which TypeScript the page is served from; frozen, the default, is the copy ~/.lp/src that the component was built from), PREPARE_ONLY=1, FAST=1 (keep the page copy of the last run, and its catalog while the descriptor is unchanged)
emulate -L zsh
setopt pipefail
here=${0:A:h}; root=${here%%/.🧬semio/*}; out="$here/🗑️generated/serve"; port=${PORT:-6078}; mkdir -p "$out"
bun=$(ls -t "$HOME"/Library/Caches/semio/runtimes/bun/*/bun "$root"/.cache/b/t/m/bun/*/bun 2>/dev/null | head -1)
[ -x "$bun" ] || { echo "no bun runtime found; run: repo tools setup all"; exit 2; }
if [ "${PREPARE_ONLY:-0}" != 1 ] && lsof -nP -iTCP:"$port" -sTCP:LISTEN >/dev/null 2>&1; then echo "port $port is taken; stop that process first (lsof -nP -iTCP:$port -sTCP:LISTEN)"; exit 3; fi
prior="$root/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️20/COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR"
built="$root/.cache/b/p/m/browser/prototype/modules"
wasm=${LOWPOLY_WASM:-$root/.cache/b/tmp/lowpoly-frozen/target/wasm32-wasip2/debug/semio_hub_lowpoly_component.wasm}
cd "$root" || exit 2
step() { local name=$1; shift; echo "$(date +%T) $name"; "$@" 2>&1 | tee "$out/$name.log" || { echo "$name failed, log: $out/$name.log"; exit 4; } }
if [ "${SUPPORT:-0}" = 1 ] || [ ! -d "$built/🪞️vendor" ] || [ ! -d "$built/🧵️shard" ]; then step support "$bun" "$prior/claude-pane-support.ts"; fi
published="$built/💠️lowpoly/🧾️receipt.json"
if [ "${PUBLISH:-0}" = 1 ] || [ ! -f "$published" ] || [ "$wasm" -nt "$published" ]; then
  [ -f "$wasm" ] || { echo "component missing: $wasm (build it with lowpoly-native.sh wasm hub build ... -p semio-hub-lowpoly-component)"; exit 5; }
  SEMIO_NATIVE_COMPONENT_CATALOG="$root/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🗂️sources.json" step publish "$bun" "$prior/claude-pane-publish.ts" lowpoly "$wasm"
fi
served=$root; scripts=$here
case ${SOURCE:-frozen} in
  live) ;;
  frozen)
    [ "${FAST:-0}" = 1 ] && [ -d "$HOME/.lp/src/node_modules" ] || step page-copy python3 "$here/lowpoly-page-copy.py"
    mkdir -p "$HOME/.lp/src/.cache/b/p/m/browser/prototype/modules" && /usr/bin/rsync -a --delete "$built/💠️lowpoly/" "$HOME/.lp/src/.cache/b/p/m/browser/prototype/modules/💠️lowpoly/"
    served=$HOME/.lp/src; scripts=$served/.lowpoly; mkdir -p "$scripts"; cp "$here/lowpoly-session.ts" "$here/lowpoly-activate.ts" "$scripts/" ;;
  *) echo "SOURCE must be live or frozen"; exit 2 ;;
esac
cd "$served" || exit 2
if [ "$served" != "$root" ]; then
  component="🌎️hub/🧩️compositions/💠️lowpoly/🧩️component"
  if [ "${FAST:-0}" != 1 ] || ! cmp -s "$built/💠️lowpoly/🔣️.json" "$out/catalog-descriptor.json"; then
    for file in 🔣️.json 🛂️.descriptor.semio; do cp "$built/💠️lowpoly/$file" "$served/$component/$file"; done
    cp "$here/lowpoly-catalog.ts" "$scripts/"; step catalog "$bun" "$scripts/lowpoly-catalog.ts"
    cp "$built/💠️lowpoly/🔣️.json" "$out/catalog-descriptor.json"
  fi
fi
[ "$served" = "$root" ] || { cp "$here/lowpoly-styling.ts" "$scripts/"; step styling "$bun" "$scripts/lowpoly-styling.ts"; }
step session "$bun" "$scripts/lowpoly-session.ts"
export SEMIO_PLUGIN_CATALOG="$served/.cache/b/p/m/browser/prototype/sessions/lowpoly"
step activate "$bun" "$scripts/lowpoly-activate.ts"
if [ "$served" != "$root" ]; then
  find "$served" -maxdepth 3 -type l -path '*/node_modules/*' -not -path "$served/node_modules/*" -lname "$root/*" | while read -r link; do ln -sfn "$served/node_modules/${link##*/node_modules/}" "$link"; done
  cp "$here/lowpoly-page.sh" "$HOME/.lp/page.sh"
fi
[ "${PREPARE_ONLY:-0}" != 1 ] || exit 0
data="$here/🗑️generated/d"; cache="$served/.cache/b/p/m/vite/state/lowpoly-react-prototype"; mkdir -p "$data" "$cache"
cd "$served/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript" || exit 2
echo "$(date +%T) serve http://localhost:$port/ from $served"
SEMIO_PLUGIN=lowpoly SEMIO_RENDERER=react SEMIO_BUILD_MODE=prototype SEMIO_BRAND= VITE_SEMIO_PLUGIN=lowpoly VITE_SEMIO_RENDERER=react VITE_SEMIO_APP_ID= \
S_OS_PORT=$port S_LOCAL_ONLY=1 S_HUB_URL= SEMIO_VITE_HMR=0 S_DATA_DIR="$data" SEMIO_VITE_CACHE_DIRECTORY="$cache" \
  exec "$bun" "$served/node_modules/vite/bin/vite.js" --mode prototype --config "$served/✏️s/🧑‍💻dev/🎭️variants/💠️lowpoly/🏗️builder/🌐️vite/🟦️.ts" --configLoader native --port "$port" --strictPort
