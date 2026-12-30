#!/bin/zsh
# 🌐️ Turns a built lowpoly component into a static site folder from the page stage ~/.lp/stage, never from the live tree: lays newest sources (LAY=1), publishes the component with the transpile code of the stage, derives the catalog from the component's own descriptor, links the page, bundles it under the compiler lane lock and a memory grant, and publishes the site. Usage: stage-site.sh <component.wasm | published module folder> <destination>   Env: LAY=1 (relay newest sources from live tree and fleet first), LINK_ONLY=1 (stop after a clean link check), SKIP_BUNDLE=1 (publish the last bundle), MIN_DISK_GIB=18, GRANT_MB=3120, MINIFY=esbuild   Logs: 🗑️generated/stage-site/*.log   Exit: 2 missing input, 3 disk, 4 preparation failed, 5 link problems, 6 bundle failed, 7 publish failed, 8 component descriptor stale for this host
emulate -L zsh
setopt pipefail
here=${0:A:h}; live=${here%%/.🧬semio/*}; stage=${STAGE:-$HOME/.lp/stage}; log="$here/🗑️generated/stage-site"; bundle=$HOME/.lp/stage-bundle
wasm=${1:?usage: stage-site.sh <component.wasm> <destination>}; destination=${2:?usage: stage-site.sh <component.wasm> <destination>}
mkdir -p "$log"
bun=$(ls -t "$HOME"/Library/Caches/semio/runtimes/bun/*/bun 2>/dev/null | head -1)
[ -x "$bun" ] || { echo "no bun runtime found; run: repo tools setup all"; exit 2; }
[ -f "$wasm" ] || [ -f "$wasm/🧾️receipt.json" ] || { echo "component missing: $wasm"; exit 2; }
[ -d "$stage/🧰️framework" ] && [ -d "$stage/node_modules/vite" ] || [ "${LAY:-0}" = 1 ] || { echo "stage not prepared: run with LAY=1"; exit 2; }
case ${destination:A}/ in "$HOME/Documents/lowpoly.semio-tech.com/"*) echo "refusing to write the promotion folder"; exit 2 ;; esac
free=$(df -g /System/Volumes/Data | awk 'NR==2 {print $4}')
[ "$free" -ge "${MIN_DISK_GIB:-18}" ] || { echo "only $free GiB free, need ${MIN_DISK_GIB:-18}"; exit 3; }
step() { local name=$1; shift; echo "$(date +%T) $name"; "$@" > "$log/$name.log" 2>&1 || { echo "$name failed, log: $log/$name.log"; grep -v '^ *at ' "$log/$name.log" | tail -25 | cut -c1-500; exit 4; }; tail -2 "$log/$name.log" | cut -c1-300; }
if [ "${LAY:-0}" = 1 ]; then
  step modules python3 -I "$here/stage-modules.py"
  step frontend python3 -u -I "$here/stage-frontend.py" "$log/frontend-lay.json" g1-m17 g1-m21 g1-server
fi
scripts="$stage/.lowpoly"; mkdir -p "$scripts"
cp "$here"/lowpoly-{catalog,styling,session,activate,assets,publish,linkage}.ts "$here"/stage-component.ts "$scripts/"
cd "$stage" || exit 2
echo "$(date +%T) linkage"
"$bun" "$scripts/lowpoly-linkage.ts" > "$log/linkage.log" 2>&1; linked=$?
tail -5 "$log/linkage.log" | cut -c1-300
[ $linked -eq 0 ] || { echo "linkage reported problems, log: $log/linkage.log"; exit 5; }
component="🌎️hub/🧩️compositions/💠️lowpoly/🧩️component"
tool=".cache/b/p/m/browser/prototype/tools/native-transpile/darwin"
[ -d "$wasm" ] || [ -x "$stage/$tool/semio-native-transpile" ] || { mkdir -p "$stage/${tool%/*}" && cp -cR "$HOME/.lp/products/browser/prototype/tools/native-transpile/darwin" "$stage/$tool" || { echo "native transpile tool missing in ~/.lp/products"; exit 4; }; }
step component "$bun" "$scripts/stage-component.ts" "$stage" lowpoly "$wasm"
built="$stage/.cache/b/p/m/browser/prototype/modules/💠️lowpoly"
for file in 🔣️.json 🛂️.descriptor.semio; do cp "$built/$file" "$stage/$component/$file" || exit 4; done
step catalog "$bun" "$scripts/lowpoly-catalog.ts"
grep '^withheld lowpoly' "$log/catalog.log" && { echo "the component descriptor does not match this host (stale channel): the page is linked but not bundled; build the component from the same source state and run again"; exit 8; }
[ "${LINK_ONLY:-0}" != 1 ] || { echo "linked and catalog ready; stopped before the bundle"; exit 0; }
step styling "$bun" "$scripts/lowpoly-styling.ts"
step session "$bun" "$scripts/lowpoly-session.ts"
export SEMIO_PLUGIN_CATALOG="$stage/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"
products="$stage/.cache/b/p/m"
kept="$HOME/.lp/products"
for part in infinite/prototype/fonts browser/prototype/wasm-packages/{c31d3002bfa916304f57c297,0eac234ec2c308c96333b196,901f7777ac37d0b41cc143fe}; do
  [ -f "$kept/$part/.semio-artifact.json" ] || { echo "kept product missing: $kept/$part"; exit 4; }
  rm -rf "$products/$part"; mkdir -p "$products/${part%/*}" && cp -cR "$kept/$part" "$products/$part"
done
step activate "$bun" "$scripts/lowpoly-activate.ts"
dev="$stage/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev"
if [ "${SKIP_BUNDLE:-0}" != 1 ]; then
  step assets "$bun" "$scripts/lowpoly-assets.ts" "$stage" "$stage"
  cache="$stage/.cache/b/p/m/vite/state/lowpoly-site"; mkdir -p "$cache"
  echo "$(date +%T) bundle (waits for the compiler lane lock)"
  cd "$live" || exit 2
  /usr/bin/lockf -k "$HOME/.lp/stage.lock" sh "$here/granted.sh" "${GRANT_MB:-3120}" env \
    SEMIO_PLUGIN_CATALOG="$SEMIO_PLUGIN_CATALOG" SEMIO_STATIC_SITE=1 SEMIO_SITE_ENGINES=surface SEMIO_PLUGIN=lowpoly SEMIO_RENDERER=react SEMIO_BUILD_MODE=prototype SEMIO_BRAND= VITE_SEMIO_PLUGIN=lowpoly VITE_SEMIO_RENDERER=react VITE_SEMIO_APP_ID= S_LOCAL_ONLY=1 S_HUB_URL= S_DATA_DIR= SEMIO_VITE_CACHE_DIRECTORY="$cache" \
    BUN_JSC_forceRAMSize=1200000000 RAYON_NUM_THREADS=2 TOKIO_WORKER_THREADS=2 ROLLDOWN_WORKER_THREADS=2 \
    zsh -c 'cd "$1" && shift && exec /usr/bin/time -l "$@"' bundle "$dev/📦️packages/🟦️typescript" "$bun" --smol "$stage/node_modules/vite/bin/vite.js" build --mode prototype --sourcemap false --minify "${MINIFY:-esbuild}" --config "$stage/✏️s/🧑‍💻dev/🎭️variants/💠️lowpoly/🏗️builder/🌐️vite/📦️release.ts" --configLoader native --outDir "$bundle" --emptyOutDir > "$log/bundle.log" 2>&1 \
    || { echo "bundle failed, log: $log/bundle.log"; grep -v '^ *at ' "$log/bundle.log" | tail -40 | cut -c1-600; exit 6; }
  echo "bundled $(date +%T)"
fi
cd "$stage" || exit 2
"$bun" "$scripts/lowpoly-publish.ts" "$stage" "$bundle" "$destination" > "$log/site.log" 2>&1 || { echo "publish failed, log: $log/site.log"; tail -20 "$log/site.log" | cut -c1-600; exit 7; }
tail -1 "$log/site.log"
