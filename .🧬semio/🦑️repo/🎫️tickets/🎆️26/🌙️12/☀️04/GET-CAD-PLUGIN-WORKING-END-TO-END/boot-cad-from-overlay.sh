#!/usr/bin/env bash
# 🥾️ Builds the CAD wasm component and then boots the CAD playground (react, prototype) from the stage overlay, with a check before each step; stops at the first error. See playground-from-overlay.md.
# Usage: boot-cad-from-overlay.sh [describe|all|component|serve]    CUT=<64 hex> reuses a captured source cut.
# After an app channel bump run describe first: it rewrites the descriptor pairs of cad and its four extensions in the overlay; copy them to the live checkout (printed at the end) before serve.
# Use serve: the driver refuses the component step on its own ("Original parent Script process invocation required"), so all stops there too.
set -u -o pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
LIVE="${HERE%%/.🧬semio/*}"
OVERLAY="${OVERLAY:-$HOME/.l/3f08/st-agent-581eb8}"
STAGE="${STAGE:-/private/tmp/claude-501/s/289452926649/scratchpad/st}"
WHAT="${1:-serve}"
PORT="${PORT:-6020}"
STOP_GIB="${STOP_GIB:-13.6}"
COMPONENT_GIB="${COMPONENT_GIB:-20}"
SERVE_GIB="${SERVE_GIB:-28}"
MEMORY_MB="${MEMORY_MB:-5400}"
MANIFEST="🌎️hub/🧩️compositions/📐️cad/🧩️component/📦️packages/🦀️rust/Cargo.toml"
DRIVER="./🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts"
export SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}" SEMIO_REPO_SELF_REINSTALL=off SEMIO_OFFLOAD=never SEMIO_BUILD_MODE=prototype CARGO_BUILD_JOBS="${JOBS:-1}"
export SEMIO_MACHINE_STATE_DIRECTORY="$LIVE/.cache" S_OS_PORT="$PORT"
RELEASE="./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/📜️script.ts"
DESCRIBE=(cad cad-extension-aec-building cad-extension-aec-building-energy cad-extension-aec-building-structure cad-extension-spatial-shape)
DESCRIPTOR_OWNERS=("🌎️hub/🧩️compositions/📐️cad/🧩️component")
for name in "🏢️aec-building" "🔥️aec-building-energy" "🏛️aec-building-structure" "📐️spatial-shape"; do DESCRIPTOR_OWNERS+=("✏️s/🔌️plugins/📐️cad/🧩️extensions/$name/🧩️component"); done
case "$WHAT" in describe|all|component|serve) ;; *) echo "usage: $0 [describe|all|component|serve]"; exit 2 ;; esac
mkdir -p "$HERE/🗑️generated"
LOG="$HERE/🗑️generated/boot-$(date +%m%d-%H%M%S).log"
CHILD=""

say() { printf '%s %s\n' "$(date +%T)" "$*" | tee -a "$LOG"; }
fail() { say "FAILED: $*"; say "log: $LOG"; exit 1; }
# 🛰️ True for a process below the fleet's replica service: its compile checks use the live tree and lanes of their own, never the overlay.
fleet_child() {
  up="$1"
  while [ -n "$up" ] && [ "$up" -gt 1 ]; do
    ps -ww -o command= -p "$up" | grep -q 'repo replica run' && return 0
    up="$(ps -o ppid= -p "$up" | tr -d ' ')"
  done
  return 1
}

free_gib() { df -k /System/Volumes/Data | awk 'NR==2 {printf "%.1f", $4/1048576}'; }
below() { awk -v a="$1" -v b="$2" 'BEGIN {exit !(a<b)}'; }
sync_seq() { sed -nE 's/.*"seq":([0-9]+).*/\1/p' "$OVERLAY.sync.json"; }
stop_child() { [ -n "$CHILD" ] && kill -TERM "$CHILD" 2>/dev/null && { wait "$CHILD" 2>/dev/null; CHILD=""; }; }
trap 'say "stopping on request"; stop_child; exit 130' INT TERM
trap 'stop_child' EXIT

check() {
  local need="$1" step="$2" now busy memory leaked="" link target stale=0 count=0 file
  now="$(free_gib)"
  below "$now" "$need" && fail "$step: $now GiB free, needs $need GiB, short by $(awk -v have="$now" -v need="$need" 'BEGIN{printf "%.1f", need-have}') GiB (stop line $STOP_GIB GiB)"
  busy=""
  for pid in $(pgrep -f '(^|/)repo (--repo [^ ]+ )?(stage|cargo|test|test-file|dev playground) '); do
    fleet_child "$pid" || busy="$busy$(ps -ww -o pid=,command= -p "$pid" | cut -c1-160) "
  done
  [ -n "$busy" ] && fail "$step: another repo stage, cargo, test or dev command is running: $busy"
  [ -d "$OVERLAY" ] && [ -f "$OVERLAY.sync.json" ] || fail "$step: no overlay at $OVERLAY (run a repo stage command first)"
  [ -d "$STAGE/tree" ] || fail "$step: no staged tree at $STAGE/tree"
  while IFS= read -r -d '' file; do
    count=$((count+1)); cmp -s "$file" "$OVERLAY/${file#"$STAGE/tree/"}" && continue
    case "$file" in */Cargo.lock) say "$step: note, Cargo rewrote ${file#"$STAGE/tree/"} in the overlay" ;; *) stale=$((stale+1)) ;; esac
  done < <(find "$STAGE/tree" -type f -print0)
  [ "$stale" -eq 0 ] || fail "$step: $stale of $count staged files differ in the overlay (run a repo stage command to sync)"
  [ "$(sync_seq)" = "$SEQ" ] || fail "$step: the overlay was synced again while this script ran (seq $SEQ, now $(sync_seq))"
  for target in "$OVERLAY/✏️s/node_modules" "$OVERLAY/🌎️hub/node_modules" "$OVERLAY/node_modules"; do
    [ -d "$target" ] && [ ! -L "$target" ] || fail "$step: $target is missing or is a link to a live folder"
    while IFS= read -r link; do
      file="$(cd "$link" 2>/dev/null && pwd -P)" || continue
      case "$file" in "$LIVE"/.cache/*|"$LIVE"/node_modules/*) ;; "$LIVE"/*) [ -e "$OVERLAY/${file#"$LIVE"/}" ] && leaked="$link -> $file" ;; esac
    done < <(find "$target" -maxdepth 2 -type l)
  done
  [ -z "$leaked" ] || fail "$step: a package link points into live sources: $leaked"
  memory="$(repo capacity status 2>/dev/null | sed -nE '1s/^\[capacity\] ([0-9]+) MB available.*pressure ([a-z]+).*/\1 \2/p')"
  [ -n "$memory" ] || fail "$step: host capacity cannot be read"
  [ "${memory% *}" -ge "$MEMORY_MB" ] && [ "${memory#* }" = normal ] || fail "$step: ${memory% *} MB available, pressure ${memory#* }; needs $MEMORY_MB MB and normal pressure"
  say "$step: checks passed ($now GiB free, ${memory% *} MB available, $count staged files in the overlay, seq $SEQ)"
}

# 🧰️ A cleanup empties the build cache of the live checkout while a build runs, but the web engines call their pinned tools there.
keep_tools() {
  local from to="$LIVE/.cache/b/r/m/cargo/home/bin" tool
  for from in "$HOME"/.l/5986/x/p-*/m/cargo/home/bin; do
    [ -x "$from/wasm-pack" ] || continue
    for tool in "$from"/*; do
      [ -x "$to/${tool##*/}" ] && continue
      mkdir -p "$to" && cp -p "$tool" "$to/.${tool##*/}.new" && mv -f "$to/.${tool##*/}.new" "$to/${tool##*/}" && say "restored ${tool##*/} in the live build cache"
    done
    return 0
  done
}

run() {
  local step="$1" ready="$2" seen=0 status started=$SECONDS now last=$SECONDS; shift 2
  say "$step: started"
  keep_tools
  ( cd "$OVERLAY" && exec repo --repo "$OVERLAY" "$@" ) >>"$LOG" 2>&1 &
  CHILD=$!
  bash "$HERE/keep-run-prioritised.sh" "$CHILD" >>"$LOG" 2>&1 &
  while kill -0 "$CHILD" 2>/dev/null; do
    sleep 5
    keep_tools
    now="$(free_gib)"
    below "$now" "$STOP_GIB" && { stop_child; fail "$step: stopped, only $now GiB free"; }
    grep -qiE 'provisioning dependencies' "$LOG" && { stop_child; fail "$step: stopped, a dependency installation started through the shared links"; }
    if [ -n "$ready" ] && [ "$seen" -eq 0 ] && grep -qF "$ready" "$LOG"; then
      seen=1; say "$step: READY $(grep -F "$ready" "$LOG" | tail -1)"; say "$step: stop with: kill -TERM $$"
    fi
    [ $((SECONDS-last)) -ge 120 ] && { last=$SECONDS; say "$step: running for $(((SECONDS-started)/60)) min, $now GiB free"; }
  done
  wait "$CHILD"; status=$?; CHILD=""
  [ "$status" -eq 0 ] || fail "$step: exit $status; $(grep -iE '^error|error(\[E[0-9]+\])?:|refus|failed' "$LOG" | head -3 | cut -c1-300)"
  say "$step: finished in $(((SECONDS-started)/60)) min, $(free_gib) GiB free"
}

SEQ="$(sync_seq)"
say "boot of CAD from $OVERLAY, step set '$WHAT', port $PORT"
if [ "$WHAT" = describe ]; then
  check "$COMPONENT_GIB" "describe"
  run "describe" "" components describe "${DESCRIBE[@]}"
  for owner in "${DESCRIPTOR_OWNERS[@]}"; do
    for name in "🔣️.json" "🛂️.descriptor.semio"; do
      cmp -s "$OVERLAY/$owner/$name" "$LIVE/$owner/$name" || say "describe: rewritten, copy to live with: cp -p '$OVERLAY/$owner/$name' '$LIVE/$owner/$name'"
    done
  done
  say "done; log: $LOG"
  exit 0
fi
if [ "$WHAT" != serve ]; then
  check "$COMPONENT_GIB" "phase 1 wasm component"
  run "phase 1 wasm component" "" "$DRIVER" component --manifest "$MANIFEST" --facet model
fi
if [ "$WHAT" != component ]; then
  check "$SERVE_GIB" "phase 2 playground"
  lsof -nP -iTCP:"$PORT" -sTCP:LISTEN >/dev/null 2>&1 && fail "phase 2 playground: port $PORT is in use"
  run "phase 2 playground" "[dev] serving cad" dev playground cad react prototype "--source-cut${CUT:+=$CUT}"
fi
say "done; log: $LOG"
