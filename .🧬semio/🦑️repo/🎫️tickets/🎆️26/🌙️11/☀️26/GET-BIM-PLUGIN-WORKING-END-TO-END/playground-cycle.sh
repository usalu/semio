#!/bin/sh
# One build cycle on a sealed snapshot. The base snapshot is kept; nothing later runs when a step fails.
#   playground-cycle.sh prepare BASE_ROOT            base + snapshot-fixes.txt (live files) + snapshot-patches.txt (snapshot only) -> new snapshot, checked
#   playground-cycle.sh prepare-1223d BASE_ROOT      base + the changes of the frozen tree ~/.frz/bim (make-1223d.py) -> new snapshot, checked; no live file
#   playground-cycle.sh prepare-1223e BASE_ROOT      1223d snapshot + what ~/.frz/bim-1223e changed against ~/.frz/bim (make-1223e.py) -> new snapshot, checked; no live file
#   playground-cycle.sh component ROOT [NAME]        describe the BIM component, copy it to ~/.frz/bim-component-NAME and its rlibs to ~/.frz/bim-symbols-NAME
#   playground-cycle.sh serve ROOT                   engine wasm builds, then the official playground start; redirect on once the component is staged
#   playground-cycle.sh all BASE_ROOT [NAME]         the three in order
# `component` and `serve` load the sealed tooling and keep SEMIO_TOOLING_RESERVE_MIB (default 1024) free instead of the policy's reserve.
# Environment: FROM (tree the LIST files are taken from instead of the live one), LIST, PATCHES (other list files; PATCHES=/dev/null applies none), WASM=0 skips the engine wasm builds, SYMBOLS_GIB (default 6),
# IMAGE (mount of the build image), MIN_IMAGE_MIB (default 6144; serve 2048). The image has a fixed size: a step only starts with that much room
# and nothing is ever deleted; the room left during the step is logged, so a run that filled the image can be told apart.
# TOOLING (default ROOT): the tree the repo tooling is loaded from, under its live paths (tooling-from-snapshot.ts); TOOLING=live turns it off.
# `serve` belongs right after `component` (within the lane pool's 30 minute hold), so that the start reuses the lane the component was built in.
set -u
T=$(cd "$(dirname "$0")" && pwd)
step=${1:?prepare, prepare-1223d, prepare-1223e, component, serve or all}
dir=${2:?snapshot root}
name=${3:-1223c}
list=${LIST:-$T/snapshot-fixes.txt}
patches=${PATCHES:-$T/snapshot-patches.txt}
cd "$T/../../../../../../.." || exit 1
G="$T/🗑️generated"
mkdir -p "$G"
next() { echo $(($(ls "$G" | sed -n "s/^$1-\([0-9][0-9]*\)\.log\$/\1/p" | sort -n | tail -1) + 1)); }
say() { echo "[cycle] $(date +%T) $*"; }
fail() { say "FAILED: $*"; exit 1; }
image=${IMAGE:-$HOME/.l/3f08/x/p-16c1dec9/m}
left() { df -m "$image" | awk 'NR==2{print $4}'; }
room() {
  have=$(left)
  [ -n "$have" ] || fail "build image $image is not mounted"
  [ "$have" -ge "${MIN_IMAGE_MIB:-6144}" ] || fail "only $have MiB free on $image, ${MIN_IMAGE_MIB:-6144} needed; free room while no cargo runs, then repeat this step"
  say "$have MiB free on the build image"
}
# Recorded Cargo outputs of finished runs pile up on the image; only old ones go, and only while nothing builds (idle() has checked).
sweep() {
  [ -d "$image/cargo/prototype/captures" ] || return 0
  pgrep -f '[r]ustc .*--crate-name' >/dev/null && return 0
  find "$image/cargo/prototype/captures" -mindepth 1 -maxdepth 1 -name '*cargo-artifacts-*' -mmin +120 -exec rm -rf {} +
}
watch() {
  while kill -0 $$ 2>/dev/null; do
    echo "$(date +%T) image $(left) MiB, host $(df -g . | awk 'NR==2{print $4}') GiB"
    sleep 30
  done >>"$G/cycle-room-$1.log" 2>&1 &
  watcher=$!
}
unwatch() { kill "$watcher" 2>/dev/null; say "least room on the image: $(sort -k3 -n "$G/cycle-room-$1.log" | head -1)"; }
tooling() {
  [ "${TOOLING:-$dir}" = live ] && return 0
  export SEMIO_TOOLING_ROOT="${TOOLING:-$dir}" BUN_OPTIONS="--preload $T/tooling-from-snapshot.ts"
  export SEMIO_TOOLING_RESERVE_MIB="${SEMIO_TOOLING_RESERVE_MIB:-1024}"
  say "tooling loaded from $SEMIO_TOOLING_ROOT"
}
# A shell that only names the command in its text (a watcher of another session) is no build: shells do not count.
idle() { ps -axo comm=,command= | awk '$1 !~ /sh$/' | grep -qE 'script[.]ts components describe|dev playground[ ]bim' && fail "a component build or BIM playground start is running"; return 0; }

prepare() {
  say "sealing $dir + $list + $patches${FROM:+, files from $FROM}"
  repo tools exec --light bun -- "$T/snapshot-take.ts" "$dir" --patches "$patches" --list "$list" ${FROM:+--from "$FROM"} >"$G/cycle-take.log" 2>&1 ||
    { grep -a -A8 '^error' "$G/cycle-take.log" | head -20; fail "snapshot, see $G/cycle-take.log"; }
  grep -a '^\[take\]' "$G/cycle-take.log"
  root=$(sed -n 's/^\[take\] changed .*, root \(.*\) digest [0-9a-f]*$/\1/p' "$G/cycle-take.log")
  [ -n "$root" ] || fail "no sealed snapshot, see $G/cycle-take.log"
  say "membership"
  repo tools exec --light bun -- "$T/membership-check.ts" "$root" >"$G/cycle-membership.log" 2>&1 || fail "membership check, see $G/cycle-membership.log"
  grep -aq '^\[membership\] [0-9]* finding' "$G/cycle-membership.log" || fail "membership check did not finish"
  grep -a '^\[membership\] {' "$G/cycle-membership.log" | grep -v '"kind":"order"' && fail "membership"
  say "source closure"
  repo tools exec --light bun -- "$T/source-closure-check.ts" "$root" >"$G/cycle-closure.log" 2>&1 || fail "source closure, see $G/cycle-closure.log"
  grep -a '^\[closure\]' "$G/cycle-closure.log" | tail -3
  grep -aq '^\[closure\] .* 0 failure' "$G/cycle-closure.log" || fail "source closure, see $G/cycle-closure.log"
  dir=$root
  say "prepared $dir"
}

prepare_1223d() {
  overlay=$HOME/.frz/overlay-1223d
  python3 -I "$T/make-1223d.py" "$dir" "$overlay" || fail "1223d overlay"
  FROM=$overlay/tree list=$overlay/list.txt patches=/dev/null
  prepare
}

prepare_1223e() {
  overlay=$HOME/.frz/overlay-1223e
  python3 -I "$T/make-1223e.py" "$dir" "$overlay" || fail "1223e overlay"
  FROM=$overlay/tree list=$overlay/list.txt patches=/dev/null
  prepare
}

component() {
  idle
  sweep
  room
  tooling
  log="$G/components-$(next components).log"
  say "describing bim from $dir, log $log"
  watch component
  sh "$T/snapshot-build.sh" "$log" "$dir"
  code=$?
  unwatch component
  [ $code = 0 ] || fail "component build, see $log"
  python3 -I "$T/component-collect.py" "$dir" "$HOME/.frz/bim-component-$name" "$HOME/.frz/bim-symbols-$name" "${SYMBOLS_GIB:-6}" || fail "collecting the component"
  say "component ready in $HOME/.frz/bim-component-$name"
}

serve() {
  idle
  MIN_IMAGE_MIB=${MIN_IMAGE_MIB:-2048}
  room
  tooling
  if [ "${WASM:-1}" = 1 ]; then
    say "engine wasm builds"
    watch engines
    sh "$T/snapshot-wasm-proof.sh" "$dir" "$G/cycle-wasm.log"
    unwatch engines
    grep -aq '^\[proof\] exit 0 ' "$G/cycle-wasm.log" || fail "engine wasm builds, see $G/cycle-wasm.log"
  fi
  digest=$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]+"/.snapshot.json"))["digest"])' "$dir") || fail "not a snapshot: $dir"
  n=$(next playground)
  log="$G/playground-$n.log"
  say "starting $log from $digest"
  nohup sh "$T/playground-snapshot.sh" "$digest" "$log" >/dev/null 2>&1 &
  nohup sh -c '
    log=$1 root=$2 hook=$3
    sleep 30
    until grep -aqE "1/1 component\(s\) staged|component\(s\) staged, .* 0 failure" "$log"; do
      pgrep -f "dev playground bim" >/dev/null || { sleep 20; pgrep -f "dev playground bim" >/dev/null || { echo "[cycle] start ended before the component was staged"; exit 1; }; }
      sleep 5
    done
    python3 -I "$hook" on "$root" && echo "[cycle] redirect on for $root"
  ' cycle-hook "$log" "$dir" "$T/media-route-1222/local-hook.py" >"$G/cycle-hook-$n.log" 2>&1 &
  say "started; redirect report in $G/cycle-hook-$n.log; address http://localhost:6302"
}

case $step in
  prepare) prepare ;;
  prepare-1223d) prepare_1223d ;;
  prepare-1223e) prepare_1223e ;;
  component) component ;;
  serve) serve ;;
  all) prepare && component && serve ;;
  *) fail "unknown step $step" ;;
esac
