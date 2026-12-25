#!/bin/bash
# 🏗️ The release build of the Flow website inside the frozen copy, without the graph planner: build.sh [step to repeat]. A step whose log ends in "EXIT 0" is kept; the pack and the check always run. SITE_WASM_OPT=0 skips wasm-opt. Engines the catalog omits for flow are not built; SITE_BUILD_ENGINES="surface puzzle" builds them anyway.
set -u -o pipefail
HERE=$(cd "$(dirname "$0")" && pwd -P)
T=$(dirname "$HERE")
APP=${APP:-/private/tmp/claude-501/flowapp}
LOGS="$T/🗑️generated/site"
OUT=${OUT:-$T/🗑️generated/flow-site-$(date +%H%M%S)}
case "$APP" in /private/tmp/p6*|/private/tmp/l*) echo "error: $APP belongs to another build"; exit 2 ;; esac
[ -d "$APP" ] || { echo "error: no frozen copy at $APP"; exit 2; }
for name in $(env | sed -n 's/^\(SEMIO_[A-Z0-9_]*\)=.*/\1/p;s/^\(NX_[A-Z0-9_]*\)=.*/\1/p;s/^\(CARGO_[A-Z0-9_]*\)=.*/\1/p'); do unset "$name"; done
export APP SEMIO_WORKSPACE_ROOT="$APP" SEMIO_VITE_HMR=0 SEMIO_LANGUAGE=en SEMIO_OWNER_POOL=off SEMIO_BUILD_SERVICE=off SEMIO_BUILD_MODE=release SEMIO_REMOTE_CACHE_UPLOAD=false
os="🧰️framework/🛍️products/💻️os/🔨️modules"; fw="🧰️framework/🔨️modules"; lib="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
x="✏️s/🔌️plugins/🌊️flow/🧩️extensions"; catalog="$APP/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"; sessions="$APP/.cache/b/p/m/browser/release/sessions/flow"
dist="$APP/.cache/b/p/m/vite/release/$(printf 'os-dev:flow:react' | shasum -a 256 | cut -c1-16)/out"
extensions="list logic math primitive text dictionary draw bim brep"
components="flow"; for n in $extensions; do components="$components flow-extension-$n"; done
platform=$(uname -s | tr A-Z a-z)
engines="$os/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📇️catalog.json"
omitted=$(python3 -I -c 'import json,sys; print(" ".join(e for r in json.load(open(sys.argv[1])).get("omissions",[]) if r["variant"]=="flow" for e in r["engines"]))' "$APP/$engines") || exit 2
wanted() { case " $omitted " in *" $1 "*) case " ${SITE_BUILD_ENGINES:-} " in *" $1 "*) return 0 ;; esac; echo "omit  $1-wasm"; return 1 ;; esac; }
mkdir -p "$LOGS"
[ -z "${1:-}" ] || [ ! -f "$LOGS/$1.log" ] || : > "$LOGS/$1.log"

kept() { case "$(tail -1 "$LOGS/$1.log" 2>/dev/null)" in "EXIT 0 "*) echo "keep  $1"; return 0 ;; esac; return 1; }
fail() { echo "FAIL  $1, log: $LOGS/$1.log"; grep -anE "^error|error\[|error:|Error:|FAILED|refused" "$LOGS/$1.log" | head -20; tail -15 "$LOGS/$1.log"; exit 1; }

# A stage of the frozen copy through T/stage.ts: stage <name> <folder> <script> [arguments]...
stage() {
  local name=$1 code round; shift
  kept "$name" && return 0
  echo "start $name $(date '+%H:%M:%S')"
  for round in 1 2 3 4 5 6; do
    if [ -z "${SITE_WASM_OPT:-}" ]; then sh "$T/copy-stage.sh" "$name" "$@"; code=$?
    else
      (
        cd "$APP" || exit 2
        export SEMIO_WASM_OPT="$SITE_WASM_OPT"
        W="$T/../../../../../../../.cache/b/r/m/cargo/home/bin/wasm-bindgen"; [ ! -x "$W" ] || export SEMIO_TOOL_WASM_BINDGEN="$W"
        echo "START $(date '+%H:%M:%S') $*" > "$LOGS/$name.log"
        repo "$T/stage.ts" "$@" >> "$LOGS/$name.log" 2>&1; code=$?
        echo "EXIT $code $(date '+%H:%M:%S')" >> "$LOGS/$name.log"; exit $code
      ); code=$?
    fi
    [ $code = 75 ] || break; sleep 20
  done
  [ $code = 0 ] || fail "$name"
  echo "done  $name $(date '+%H:%M:%S')"
}

# A step of this script itself: step <name> <function>
step() {
  local name=$1 code; shift
  kept "$name" && return 0
  echo "start $name $(date '+%H:%M:%S')"
  (cd "$APP" && "$@") > "$LOGS/$name.log" 2>&1; code=$?
  echo "EXIT $code $(date '+%H:%M:%S')" >> "$LOGS/$name.log"
  [ $code = 0 ] || fail "$name"
  echo "done  $name $(date '+%H:%M:%S')"
  [ "${STOP_AFTER:-}" != "$name" ] || exit 0
}

# A catalogue or session file must name what the later stages build: require <variant|plugin> <file> <names>
require() {
  python3 -I -c '
import json,sys
kind,path,names=sys.argv[1],sys.argv[2],sys.argv[3].split()
have={row["variant" if kind=="variant" else "pluginId"] for row in json.load(open(path))}
missing=[n for n in names if n not in have]
sys.exit(f"error: {path} lacks {missing}" if missing else 0)' "$@"
}

# A heavy command waits for its memory in the queue of this machine and runs with the grant, as the memory warden asks: granted <megabytes> <command>...
granted() { local memory=$1; shift; repo capacity run "--memory=$memory" -- "$@"; }

# The describe command compiles through the native driver, which only the root command authority of launch.ts may start.
# One run links, describes, transpiles and publishes all ten components. SNAPSHOT=<managed snapshot folder> compiles an earlier source image again, so that its finished units are reused although describing changed descriptor files in the copy.
# DESCRIBE="names" describes only these components and STOP_AFTER=<step> ends the script after a step.
# A unit that only waited too long for memory ends the round; its finished units are kept, so the round is repeated while rounds make progress.
describe() {
  local round
  for round in 1 2 3 4 5 6; do
    granted 1792 repo "$HERE/launch.ts" "$APP" "$lib/🎛️commands/🚀️release/📜️script.ts" components describe ${DESCRIBE:-$components} --profile release --facet browser ${SNAPSHOT:+--snapshot-root "$SNAPSHOT"} && return 0
    python3 -I "$T/driver-errors.py" 3 | grep -aE '(^ *|: )error(\[E|:)' | grep -avE 'could not compile|Native build failed' && return 1
    echo "round $round ended without a compile error of its own; repeating"; sleep 10
  done
  return 1
}

session() {
  require variant "$catalog/🎠️playgrounds.json" flow || return 1
  SITE_PLUGIN_CATALOG="$catalog" granted 1792 repo "$HERE/launch.ts" "$APP" "$os/🔌️plugin/📇️registry/📜️script.ts" session flow || return 1
  require plugin "$sessions/🔌️plugins.json" "$components"
}

# The bundler does not empty its folder, so an earlier output is moved aside to keep stale files out of the site.
bundle() {
  require plugin "$sessions/🔌️plugins.json" "$components" || return 1
  [ ! -d "$dist" ] || mv "$dist" "$dist-$(date +%Y%m%d%H%M%S)" || return 1
  SEMIO_STATIC_SITE=1 S_DATA_DIR=/semio SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SITE_PLUGIN_CATALOG="$sessions" \
    granted 2048 repo "$HERE/launch.ts" "$APP" "$os/🧑‍💻dev/🚚️distribution/📜️script.ts" build flow react release || return 1
  [ -f "$dist/index.html" ] || { echo "error: no index.html in $dist"; return 1; }
}

pack() { repo "$HERE/pack.ts" "$dist" "$OUT" --site "$HERE/flow.json" --license "$APP/LICENSE.md" --modules "$APP/node_modules" --notice-file "$APP/$fw/🖼️assets/📃️list/⚖️licenses.csv"; }

check() {
  local mail; mail=$(git -C "$T" config user.email | cut -d@ -f1)
  repo "$HERE/check.ts" "$OUT" --site "$HERE/flow.json" --forbid "$USER" ${mail:+--forbid "$mail"}
}

free=$(df -g "$APP" | awk 'END{print $4}')
[ "$free" -ge 14 ] || { echo "error: less than 14 GB free"; exit 1; }

# Stage names follow T/release-prerequisites.sh and T/release-site.sh, so what those finished is kept.
stage wasm-opt . "$lib/⚡️caching/🚀️bootstrap/🛠️tools/🕸️wasm/📜️script.ts" prepare
stage describe-tool "$os/🔌️plugin/🖨️describe/📦️packages/🦀️rust" ./📜️script.ts release-tool "--host-platform=$platform"
stage transpile "$os/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile" ./📜️script.ts build "--host-platform=$platform"
step site-describe describe
stage site-catalogue "✏️s/🧑‍💻dev" ./🧩️catalog/📣️publication/📜️script.ts generate
stage format-claims "✏️s/🧑‍💻dev" ./📜️script.ts stdio-format-claims
step site-session session
stage flow-wasm "$os/🌊️flow/🎁️browser-package/📦️packages/🦀️rust" ../../🏗️build/📜️script.ts wasm
! wanted surface || stage surface-wasm "$fw/🗺️surface/📦️packages/🦀️rust" ./📜️script.ts wasm
stage editor-wasm "$fw/✍️editor/📦️packages/🦀️rust" ./📜️script.ts wasm
stage graph-wasm "$os/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust" ./📜️script.ts wasm
! wanted puzzle || stage puzzle-wasm "🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust" ./📜️script.ts wasm
stage fonts "$os/♾️infinite/📦️packages/🦀️rust" ./📜️script.ts fonts
stage assets "$fw/🖼️assets/📦️packages/🟦️typescript" ./📜️script.ts build
stage runtime-assets "$fw/🖼️canvas/📦️packages/🦀️rust" ./📜️script.ts stage-runtime-assets
stage stage-support "$os/🔌️plugin/📦️packages/🟦️typescript" 📜️script.ts support
step site-static-bundle bundle
for name in site-pack site-check; do [ ! -f "$LOGS/$name.log" ] || : > "$LOGS/$name.log"; done
step site-pack pack
step site-check check
cat "$LOGS/site-check.log"
echo "site folder: $OUT (serve: repo $HERE/serve.ts $OUT 8799; publish: bash $HERE/publish.sh $OUT)"
