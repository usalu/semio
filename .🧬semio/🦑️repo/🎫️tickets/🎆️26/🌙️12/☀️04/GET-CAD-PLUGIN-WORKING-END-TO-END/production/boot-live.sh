#!/usr/bin/env bash
# 🥾️ Boots the CAD playground (react, prototype) of the live tree with native tools, one resumable step per product. See boot-live.md.
# Usage: boot-live.sh [all|freeze|manifests|tools|cargo|modules|catalog|imports|serve|status] [component...]
#   JOBS=3 cargo jobs, FREE_MB=1500 memory floor, FREE_GIB=12 disk floor, ROOT_DIR=~/.sbc (own sources and targets),
#   SRC=live builds from the live tree instead of the frozen clone, REFREEZE=1 clones again, FORCE=1 rebuilds finished steps,
#   PORT=6020, COMMIT_DESCRIPTOR=0 keeps the live descriptor pairs (cad then stays withheld from the catalog).
set -u -o pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
TICKET="${HERE%/production}"
LIVE="${HERE%%/.🧬semio/*}"
ROOT_DIR="${ROOT_DIR:-$HOME/.sbc}"
FROZEN="$ROOT_DIR/s"
[ "${SRC:-frozen}" = live ] && SOURCE="$LIVE" || SOURCE="$FROZEN"
JOBS="${JOBS:-3}"; FREE_MB="${FREE_MB:-1500}"; FREE_GIB="${FREE_GIB:-12}"; PORT="${PORT:-6020}"
LOGS="$TICKET/🗑️generated/boot-live"
TOOLCHAIN="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
BUN="$(find "$LIVE/.cache/b/t/m/bun" -type f -name bun -perm +111 2>/dev/null | head -1)"
LIVE="${SITE_TREE:-$LIVE}"
ALL=(cad cad-extension-aec-building cad-extension-aec-building-energy cad-extension-aec-building-structure cad-extension-spatial-shape)
WHAT="${1:-all}"; [ $# -gt 0 ] && shift
[ $# -gt 0 ] && PICK=("$@") || PICK=(${COMPONENTS:-cad})
export SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}" SEMIO_BUILD_MODE=prototype SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off BOOT_LIVE_ROOT="$LIVE" BOOT_SOURCE_ROOT="$SOURCE"
mkdir -p "$LOGS" "$ROOT_DIR"
CHILD=""

say() { printf '%s %s\n' "$(date +%T)" "$*" | tee -a "$LOGS/boot-live.log"; }
fail() { say "FAILED: $*"; exit 1; }
available_mb() { vm_stat | awk '/page size of/ {size=$8} /^Pages (free|inactive|speculative|purgeable):/ {gsub("\\.","",$NF); pages+=$NF} END {printf "%d", pages*size/1048576}'; }
free_gib() { df -k /System/Volumes/Data | awk 'NR==2 {printf "%d", $4/1048576}'; }
kill_tree() { local child; for child in $(pgrep -P "$1"); do kill_tree "$child"; done; kill -TERM "$1" 2>/dev/null; }
stop_child() { [ -n "$CHILD" ] && kill_tree "$CHILD" && wait "$CHILD" 2>/dev/null; CHILD=""; }
trap 'say "stopping on request"; stop_child; exit 130' INT TERM
trap stop_child EXIT
ts() { "$BUN" "$HERE/boot-live.ts" "$@"; }

# run <step> <log> <command...>: memory and disk watched; only this script's own process tree is ever signalled.
run() {
  local step="$1" log="$LOGS/$2" started=$SECONDS last=$SECONDS status; shift 2
  say "$step: started (log $log, $(available_mb) MB available, $(free_gib) GiB free)"
  "$@" >"$log" 2>&1 &
  CHILD=$!
  while kill -0 "$CHILD" 2>/dev/null; do
    sleep 3
    [ "$(available_mb)" -lt "$FREE_MB" ] && { stop_child; fail "$step: stopped, less than $FREE_MB MB memory available; run again (finished units stay), if needed with JOBS=$((JOBS>1?JOBS-1:1))"; }
    [ "$(free_gib)" -lt "$FREE_GIB" ] && { stop_child; fail "$step: stopped, less than $FREE_GIB GiB disk free"; }
    [ $((SECONDS-last)) -ge 60 ] && { last=$SECONDS; say "$step: $(((SECONDS-started)/60)) min, $(available_mb) MB available; $(tail -1 "$log" | cut -c1-140)"; }
  done
  wait "$CHILD"; status=$?; CHILD=""
  [ "$status" -eq 0 ] || fail "$step: exit $status; $(LC_ALL=C grep -aE '^(error|Error)|error(\[E[0-9]+\])?:' "$log" | head -3 | cut -c1-300)"
  say "$step: finished in $((SECONDS-started)) s"
}

# 🧊️ APFS clone of the sources without caches, git, dependencies and tickets; cargo then reads bytes no parallel edit can change.
freeze() {
  [ "$SOURCE" = "$LIVE" ] && { say "freeze: skipped (SRC=live)"; return; }
  [ -f "$FROZEN/.frozen" ] && [ "${REFREEZE:-0}" != 1 ] && { say "freeze: kept, cloned $(cat "$FROZEN/.frozen") (REFREEZE=1 clones again)"; return; }
  run freeze freeze.log python3 -I "$HERE/boot-live-freeze.py" "$LIVE" "$FROZEN"
  manifests
}
manifests() { run manifests manifests.log ts manifests; tail -8 "$LOGS/manifests.log"; }

binary() { printf '%s' "$ROOT_DIR/t/wasm32-wasip2/${GUEST_MODE:-prototype}/$(printf '%s' "$1" | tr - _).wasm"; }
package() {
  case "$1" in
    cad) echo semio-hub-cad-component ;;
    cad-extension-aec-building) echo semio-s-plugin-cad-aec-building-component ;;
    cad-extension-aec-building-energy) echo semio-s-plugin-cad-aec-energy-component ;;
    cad-extension-aec-building-structure) echo semio-s-plugin-cad-aec-structure-component ;;
    cad-extension-spatial-shape) echo semio-s-plugin-cad-spatial-shape-component ;;
    *) fail "unknown component $1" ;;
  esac
}

compile() {
  local id="$1" args=()
  while IFS= read -r -d '' one; do args+=("$one"); done < <(ts cargo-arguments "$id")
  [ ${#args[@]} -gt 0 ] || fail "cargo $id: no arguments"
  run "cargo $id (JOBS=$JOBS)" "cargo-$id.log" env -C "$SOURCE" PATH="$TOOLCHAIN:$PATH" CARGO_HOME="$LIVE/.cache/b/r/m/cargo/home" CARGO_BUILD_RUSTC="$TOOLCHAIN/rustc" CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= \
    CARGO_BUILD_TARGET_DIR="$ROOT_DIR/t" CARGO_BUILD_BUILD_DIR="$ROOT_DIR/b" CARGO_INCREMENTAL=0 CARGO_TERM_COLOR=never "$TOOLCHAIN/cargo" "${args[@]}" -j "$JOBS"
}

cargo_step() {
  local id wasm
  for id in "${PICK[@]}"; do
    wasm="$(binary "$(package "$id")")"
    compile "$id"
    [ -f "$wasm" ] || fail "cargo $id: no $wasm"
    say "cargo $id: $(du -h "$wasm" | cut -f1) $wasm"
  done
}

tools() {
  run support support.log ts support
  run "web engines" engines.log ts engines
  tail -4 "$LOGS/engines.log"
}

modules() {
  local id wasm flag=""
  [ "${COMMIT_DESCRIPTOR:-1}" = 1 ] && flag=--commit-descriptor
  for id in "${PICK[@]}"; do
    wasm="$(binary "$(package "$id")")"
    [ -f "$wasm" ] || fail "modules $id: run the cargo step first"
    run "module $id" "module-$id.log" ts materialize "$id" "$wasm" $flag
  done
}

catalog() {
  run catalog catalog.log ts catalog
  tail -1 "$LOGS/catalog.log"
  run activation activate.log ts activate
  tail -1 "$LOGS/activate.log"
}

# 🔗️ Bundles the browser entry without writing: half-landed live edits (missing files or exports) show here in a second.
imports() {
  (cd "$LIVE" && node "$HERE/boot-live-sources.mjs") >"$LOGS/sources.log" 2>&1; say "sources: $(head -1 "$LOGS/sources.log") (list in $LOGS/sources.log)"
  if (cd "$LIVE" && node "$HERE/boot-live-imports.mjs") >"$LOGS/imports.log" 2>&1 && grep -q '^ok' "$LOGS/imports.log"; then say "imports: $(head -1 "$LOGS/imports.log")"; return 0; fi
  say "imports: the live browser sources do not link"; cut -c1-260 "$LOGS/imports.log" | tee -a "$LOGS/boot-live.log"; return 1
}

serve() {
  imports || say "serve: starting anyway; the page shows an error overlay until the above is fixed"
  local env_rows=()
  while IFS= read -r -d '' one; do env_rows+=("$one"); done < <(ts serve-environment)
  lsof -nP -iTCP:"$PORT" -sTCP:LISTEN >/dev/null 2>&1 && fail "serve: port $PORT is in use"
  say "serve: http://127.0.0.1:$PORT (Ctrl-C stops; log $LOGS/serve.log)"
  run serve serve.log env -C "$LIVE/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript" "${env_rows[@]}" S_OS_PORT="$PORT" "$BUN" --bun "$LIVE/node_modules/vite/bin/vite.js" \
    --config "$LIVE/✏️s/🧑‍💻dev/🎭️variants/📐️cad/🏗️builder/🌐️vite/🟦️.ts" --configLoader native --mode prototype --host 127.0.0.1 --port "$PORT" --strictPort
}

status() {
  say "bun $BUN; source $SOURCE; own root $ROOT_DIR; $(available_mb) MB available, $(free_gib) GiB free"
  local id wasm
  for id in "${ALL[@]}"; do wasm="$(binary "$(package "$id")")"; say "$id: wasm $([ -f "$wasm" ] && echo built || echo missing)"; done
}

[ -x "$BUN" ] || fail "no bun below $LIVE/.cache/b/t/m/bun"
case "$WHAT" in
  freeze) freeze ;;
  manifests) manifests ;;
  cargo) freeze; cargo_step ;;
  tools) tools ;;
  modules) modules ;;
  catalog) catalog ;;
  imports) imports ;;
  serve) serve ;;
  status) status ;;
  all)
    freeze
    tools
    for id in "${PICK[@]}"; do
      if [ "${FORCE:-0}" = 1 ] || [ ! -f "$(binary "$(package "$id")")" ]; then PICK_ONE="$id"; ( PICK=("$PICK_ONE"); cargo_step ) || exit 1; fi
    done
    modules; catalog; serve ;;
  *) echo "usage: $0 [all|freeze|manifests|tools|cargo|modules|catalog|imports|serve|status] [component...]"; exit 2 ;;
esac
