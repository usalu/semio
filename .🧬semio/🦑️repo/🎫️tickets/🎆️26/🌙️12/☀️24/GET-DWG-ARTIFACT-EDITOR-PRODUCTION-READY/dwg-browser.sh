#!/bin/bash
# 🖊️ From the frozen copy to the DWG editor as a static site. Usage: dwg-browser.sh [step|all|serve] ; DRY_RUN=1 prints the plan.
# Steps: prepare libraries component transpile session bundle pack check. `all` skips finished steps; naming a step runs it again.
# `repo` runs from the live checkout and uses the copy only as data. Nothing outside the copy, the target folder and OUT is written.
#   SOURCE (/private/tmp/dwg-src)  DONOR (/private/tmp/p6/app, read only)  TARGET (/private/tmp/dwg-target)  OUT (/private/tmp/dwg-site)
#   VARIANT stdio-dwg-ac1024   JOBS cargo jobs (2)   MEMORY MB of the component step (3600)   FLOOR GB that stay free (10)   PORT (8799)
set -u -o pipefail
TICKET="$(cd "$(dirname "$0")" && pwd)"
LIVE="${TICKET%/.🧬semio/*}"
SOURCE="${SOURCE:-/private/tmp/dwg-src}" DONOR="${DONOR:-/private/tmp/p6/app}" TARGET="${TARGET:-/private/tmp/dwg-target}" OUT="${OUT:-/private/tmp/dwg-site}"
VARIANT="${VARIANT:-stdio-dwg-ac1024}" JOBS="${JOBS:-2}" MEMORY="${MEMORY:-3600}" FLOOR="${FLOOR:-10}" PORT="${PORT:-8799}"
DWG="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg"
# The version to build: the reviewed copy, so that a sync of the live folder during the build cannot change it.
DWG_FROM="${DWG_FROM:-$LIVE/$DWG}"
DIST="$SOURCE/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📤️distribution/release"
LOGS="$TICKET/🗑️generated/dwg-browser"
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_WASM_OPT=0 SEMIO_LANGUAGE=en
cd "$LIVE" || exit 2

free() { df -g /private/tmp | awk 'END{print $4}'; }
# need <memory MB> <disk GB added, estimate>
need() {
  echo "  memory $1 MB, disk about $2 GB, free now $(free) GB"
  [ -n "${DRY_RUN:-}" ] || [ "$(free)" -ge $((FLOOR + $2)) ] || { echo "error: needs $((FLOOR + $2)) GB free ($FLOOR GB stay free)"; return 1; }
}
# admit <memory MB> <command...>: the host's memory guard decides when the command starts.
admit() {
  local memory="$1"; shift
  if [ -n "${DRY_RUN:-}" ]; then echo "  would run: repo capacity run --memory=$memory -- $*"; else repo capacity run --memory="$memory" -- "$@"; fi
}

declaration() {
  local variant="✏️s/🧑‍💻dev/🎭️variants/🖊️stdio-dwg" manifest="🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧩️component/📦️packages/🦀️rust/Cargo.toml"
  mkdir -p "$SOURCE/$variant" && cp -c -R "$LIVE/$variant/." "$SOURCE/$variant/" && chmod u+w "$SOURCE/$manifest" && cp -c "$LIVE/$manifest" "$SOURCE/$manifest" &&
    rsync -a --checksum --delete "$DWG_FROM/" "$SOURCE/$DWG/" && repo "$TICKET/site/overlay.ts" "$SOURCE"
}

prepare() {
  need 300 0 || return 1
  if [ -n "${DRY_RUN:-}" ]; then repo "$TICKET/site/overlay.ts" "$SOURCE" --check; return; fi
  declaration && repo "$TICKET/site/prepare.ts" "$SOURCE" "$DONOR" && repo "$TICKET/site/support.ts" "$SOURCE" &&
    repo "$TICKET/site/closure.ts" "$SOURCE" semio-hub-stdio-component semio-hub-stdio-cad-component
}

descendants() { local child; for child in $(pgrep -P "$1"); do descendants "$child"; echo "$child"; done; }

# The release component profile comes from the copy's own policy; stack and memory maximum from its .cargo/config.toml.
build() {
  local memory="$1" disk="$2" packages=() name; shift 2
  for name in "$@"; do packages+=(-p "$name"); done
  need "$memory" "$disk" || return 1
  local selectors=() line
  if [ -z "${DRY_RUN:-}" ]; then declaration || return 1; fi
  while IFS= read -r line; do selectors+=(--config "$line"); done < <(repo "$TICKET/site/profile.ts" "$SOURCE" semio-hub-stdio-cad-component)
  [ "${#selectors[@]}" -gt 0 ] || { echo "error: no cargo profile"; return 1; }
  if [ -n "${DRY_RUN:-}" ]; then
    echo "  would run: repo capacity run --memory=$memory -- cargo build ${packages[*]} --target wasm32-wasip2 --release (+ $((${#selectors[@]} / 2)) --config selectors, JOBS=$JOBS, target $TARGET)"
    return 0
  fi
  mkdir -p "$TARGET"
  # One cargo at a time on the shared target folder, the same lock as native-cargo.sh.
  until mkdir /private/tmp/dwg-target.lock 2>/dev/null; do
    sleep 10
    kill -0 "$(cat /private/tmp/dwg-target.lock/pid 2>/dev/null)" 2>/dev/null || { rm -f /private/tmp/dwg-target.lock/pid; rmdir /private/tmp/dwg-target.lock 2>/dev/null; }
  done
  echo $$ > /private/tmp/dwg-target.lock/pid
  repo capacity run --memory="$memory" -- env CARGO_TARGET_DIR="$TARGET" CARGO_BUILD_BUILD_DIR="$TARGET/b" RUSTC="$(rustup which rustc)" RUSTC_WRAPPER= RUSTC_WORKSPACE_WRAPPER= CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS="$JOBS" SEMIO_BUILD_MODE=release \
    sh -c 'cd "$0" && exec cargo "$@"' "$SOURCE" build --manifest-path "$SOURCE/🌎️hub/Cargo.toml" "${packages[@]}" --target wasm32-wasip2 --release "${selectors[@]}" &
  local build=$!
  while kill -0 "$build" 2>/dev/null; do
    if [ "$(free)" -lt "$FLOOR" ]; then echo "error: disk below $FLOOR GB, stopping this build"; kill $(descendants "$build") "$build" 2>/dev/null; break; fi
    sleep 5
  done
  wait "$build"; local status=$?
  rm -f /private/tmp/dwg-target.lock/pid && rmdir /private/tmp/dwg-target.lock
  return "$status"
}

# Everything but the two links, so that only those need the large reservation.
libraries() { JOBS=1 build 1300 1 semio-plugin semio-plugin-reactor-app semio-s-artifact-stdio-contract semio-s-artifact-stdio-dwg semio-s-artifact-stdio-dwg-editor semio-s-artifact-stdio-dwg-editor-ac1018; }
component() { JOBS=1 build "$MEMORY" 1 semio-hub-stdio-component semio-hub-stdio-cad-component; }

transpile() {
  need 3000 1 || return 1
  if [ -n "${DRY_RUN:-}" ]; then repo "$TICKET/site/transpile.ts" "$SOURCE" "$TARGET" --check || return 1; fi
  admit 3000 repo "$TICKET/site/transpile.ts" "$SOURCE" "$TARGET"
}

session() {
  need 600 0 || return 1
  if [ -n "${DRY_RUN:-}" ]; then repo "$TICKET/site/session.ts" "$SOURCE" "$VARIANT" --check || return 1; fi
  admit 600 repo "$TICKET/site/session.ts" "$SOURCE" "$VARIANT"
}

bundle() {
  need 4000 1 || return 1
  if [ -n "${DRY_RUN:-}" ]; then SEMIO_PLUGIN_CATALOG="$DONOR/.cache/b/p/m/browser/release/sessions/raster" repo "$TICKET/site/bundle.ts" "$SOURCE" "$VARIANT" --check || return 1; fi
  admit 4000 repo "$TICKET/site/bundle.ts" "$SOURCE" "$VARIANT"
}

pack() {
  need 1000 1 || return 1
  if [ -z "${DRY_RUN:-}" ]; then
    [ -f "$DIST/index.html" ] || { echo "error: no distribution at $DIST"; return 1; }
    if [ -e "$OUT" ]; then mv "$OUT" "$OUT.previous-$(date +%s)" || return 1; fi
  fi
  admit 1000 repo "$TICKET/site/pack.ts" "$DIST" "$OUT" --site "$LIVE/✏️s/🧑‍💻dev/🎭️variants/🖊️stdio-dwg/🌐️site/🔣️.json" --license "$SOURCE/LICENSE.md" --modules "$SOURCE/node_modules" \
    --packages react,react-dom,three,@react-three/fiber --notice-file "$SOURCE/🧰️framework/🔨️modules/🖼️assets/📃️list/⚖️licenses.csv"
}

check() {
  need 300 0 || return 1
  local mail; mail=$(git -C "$LIVE" config user.email | cut -d@ -f1)
  if [ -n "${DRY_RUN:-}" ]; then echo "  would run: check.ts $OUT (forbids the local user and mail names)"; return 0; fi
  repo capacity run --memory=300 -- repo "$TICKET/site/check.ts" "$OUT" --forbid "$USER" --forbid "$mail"
}

serve() {
  echo "  memory 200 MB, disk 0 GB"
  if [ -n "${DRY_RUN:-}" ]; then echo "  would run: repo $TICKET/site/serve.ts $OUT $PORT"; return 0; fi
  ! lsof -nP -iTCP:"$PORT" -sTCP:LISTEN >/dev/null || { echo "error: port $PORT is taken"; return 1; }
  repo "$TICKET/site/serve.ts" "$OUT" "$PORT"
}

# step <name> <again: non-empty runs a finished step once more>
step() {
  local name="$1" again="$2"
  echo "start $name $(date '+%H:%M:%S')"
  if [ -n "${DRY_RUN:-}" ]; then "$name" || { echo "FAIL  $name"; exit 1; }; return 0; fi
  mkdir -p "$LOGS"
  if [ -z "$again" ] && [ -f "$LOGS/$name.done" ]; then echo "skip  $name"; return 0; fi
  local began=$SECONDS
  "$name" 2>&1 | tee "$LOGS/$name.log"
  if [ "${PIPESTATUS[0]}" -eq 0 ]; then echo "done  $name $((SECONDS - began)) s" | tee -a "$LOGS/times.txt"; touch "$LOGS/$name.done"
  else echo "FAIL  $name $((SECONDS - began)) s, log: $LOGS/$name.log" | tee -a "$LOGS/times.txt"; exit 1; fi
}

case "${1:-all}" in
  all) for name in prepare libraries component transpile session bundle pack check; do step "$name" ""; done ;;
  serve) serve ;;
  prepare|libraries|component|transpile|session|bundle|pack|check) step "$1" again ;;
  *) echo "usage: dwg-browser.sh [prepare|libraries|component|transpile|session|bundle|pack|check|serve|all]"; exit 2 ;;
esac
