#!/bin/sh
# 🌐️ Staged Layout component -> published dry run of layout.semio-tech.com, without the graph planner: site.sh [step]...
# Steps: assets support fonts catalog session check config build publish (none = all of them, in this order); preview serves the delivered form.
T=$(cd "$(dirname "$0")" && pwd -P); ROOT=$(cd "$T/../../../../../../.." && pwd -P); G="$T/🗑️generated"; mkdir -p "$G"; cd "$ROOT" || exit 2
FLOW="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-FLOW-PLUGIN-WORKING-END-TO-END"
for name in $(env | sed -n 's/^\(SEMIO_[A-Z0-9_]*\)=.*/\1/p;s/^\(NX_[A-Z0-9_]*\)=.*/\1/p;s/^\(CARGO_[A-Z0-9_]*\)=.*/\1/p'); do case $name in SEMIO_SITE_*) ;; *) unset "$name" ;; esac; done
export APP="$ROOT" SEMIO_WORKSPACE_ROOT="$ROOT" SEMIO_LANGUAGE=en SEMIO_OWNER_POOL=off SEMIO_BUILD_SERVICE=off SEMIO_BUILD_MODE=release SEMIO_OFFLOAD=never SEMIO_REMOTE_CACHE_UPLOAD=false
export SEMIO_PLUGIN_CATALOG="$ROOT/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"
BUN=$(command -v bun || ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun "$HOME"/.cache/semio/runtimes/bun/*/bun 2>/dev/null | head -1)
M="${SEMIO_MACHINE_STATE_DIRECTORY:-$ROOT/.cache}/b/p/m"; SITE="$M/vite/release/layout-site-direct"; OUT="$SITE/out"
DEV="🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev"; OS="🧰️framework/🛍️products/💻️os/🔨️modules"
DEST=${SEMIO_SITE_DESTINATION:-$HOME/Documents/layout.semio-tech.com}; PORT=${SEMIO_SITE_PORT:-8137}

need() { [ -e "$1" ] || { echo "MISSING $1${2:+ ($2)}"; return 1; }; }
idle() { ! pgrep -f 'LAYOUT-CARD-EXTENSIONS/component.sh' >/dev/null || { echo "the component is still compiling; run this step afterwards"; return 1; }; }
stage() { need "$FLOW/stage.ts" "stage runner of the Flow ticket" && repo "$FLOW/stage.ts" "$@"; }
publish() { need "$OUT/index.html" "site.sh build" && repo --language=en "./$DEV/🌐️site/📜️script.ts" publish --build "$OUT" --contribution '✏️s/🧑‍💻dev/🎭️variants/📏️layout/🧬️schema/🔣️.json' --variants layout --destination "$@"; }

assets() {
  stage '🧰️framework/🔨️modules/🖼️assets/📦️packages/🟦️typescript' ./📜️script.ts build &&
  stage '🧰️framework/🔨️modules/🖼️canvas/📦️packages/🦀️rust' ./📜️script.ts stage-runtime-assets
}
support() {
  if [ -d "$M/browser/release/modules/🪞️vendor" ] && [ -d "$M/browser/release/modules/🧵️shard" ]; then echo "support present"; else stage "$OS/🔌️plugin/📦️packages/🟦️typescript" ./📜️script.ts support; fi
}
fonts() {
  [ ! -d "$M/infinite/release/fonts" ] || { echo "fonts present"; return 0; }
  idle || return 1
  echo "building the font packer (cargo release build with one dependency, typst-assets)"
  stage '🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/📦️packages/🦀️rust' ./📜️script.ts build &&
  stage "$OS/♾️infinite/📦️packages/🦀️rust" ./📜️script.ts fonts
}
catalog() {
  need "$ROOT/✏️s/🧑‍💻dev/🧩️catalog/📣️publication/📜️script.ts" && stage '✏️s/🧑‍💻dev' ./🧩️catalog/📣️publication/📜️script.ts generate &&
  { grep -q '"layout"' "$SEMIO_PLUGIN_CATALOG/🎠️playgrounds.json" || { echo "MISSING layout in the catalog:"; grep -A4 '"pluginId": "layout"' "$SEMIO_PLUGIN_CATALOG/🩺️diagnostics.json"; return 1; }; }
}
inputs() { need "$BUN" "bun runtime" && need "$SEMIO_PLUGIN_CATALOG/🎠️playgrounds.json" "site.sh catalog" && SEMIO_PLUGIN=layout SEMIO_RENDERER=react SEMIO_VITE_CACHE_DIRECTORY="$M/vite-layout-site" "$BUN" "$T/site-inputs.ts" "$1"; }
session() { inputs session; }
check() { inputs check; }
config() { inputs config; }
build() {
  idle && check && need "$ROOT/node_modules/vite/bin/vite.js" "repo dependencies ensure" || return 1
  (cd "$DEV/📦️packages/🟦️typescript" && SEMIO_PLUGIN=layout SEMIO_RENDERER=react SEMIO_VITE_CACHE_DIRECTORY="$M/vite-layout-site" \
    "$BUN" --bun "$ROOT/node_modules/vite/bin/vite.js" build --configLoader native --config "$T/site-vite.ts" --base / --mode release --minify esbuild --outDir "$OUT" --emptyOutDir) &&
  need "$OUT/index.html"
}
preview() { publish "$SITE/preview" && need "$FLOW/pages-server.mjs" && exec node "$FLOW/pages-server.mjs" "$SITE/preview" "$PORT"; }

[ $# -gt 0 ] || set -- assets support fonts catalog session check config build publish
for step in "$@"; do
  LOG="$G/site-$step.log"; START=$(date +%s); echo "== $step $(date +%T) (log $LOG)"
  case $step in
    assets|support|fonts|catalog|session|check|config|build) "$step" > "$LOG" 2>&1 ;;
    publish) publish "$DEST" --dry-run > "$LOG" 2>&1 ;;
    refresh) publish "$SITE/preview" > "$LOG" 2>&1 ;;
    preview) preview; exit $? ;;
    *) echo "unknown step $step"; exit 2 ;;
  esac
  code=$?
  [ $code != 0 ] || grep -aE '^(Would publish|Published|session |all build|vite configuration|support present|fonts present)' "$LOG" | cut -c1-300 | head -20
  [ $code = 0 ] || { tail -15 "$LOG" | cut -c1-300; echo "== $step FAILED ($code); repeat: sh '$T/site.sh' $step"; exit $code; }
  echo "== $step ok in $(($(date +%s) - START)) s"
done
