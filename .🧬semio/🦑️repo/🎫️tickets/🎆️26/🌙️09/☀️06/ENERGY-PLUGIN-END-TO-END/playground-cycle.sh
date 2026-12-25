#!/bin/sh
# One build cycle on a sealed snapshot (BIM's playground-cycle.sh, cut to what the energy site needs). The base snapshot is kept; nothing later runs when a step fails.
#   playground-cycle.sh prepare BASE_ROOT            base + the LIST files of FROM + PATCHES -> new snapshot, membership and source closure checked
#   playground-cycle.sh component ROOT [NAME]        describe the energy component, copy it to ~/.frz/energy-component-NAME and its rlibs to ~/.frz/energy-symbols-NAME
# `component` loads the sealed tooling and keeps SEMIO_TOOLING_RESERVE_MIB (default 1024) free. Nothing on the build image is ever deleted.
set -u
T=$(cd "$(dirname "$0")" && pwd)
step=${1:?prepare or component}
dir=${2:?snapshot root}
name=${3:-energy1}
list=${LIST:-$T/energy-tree.list}
patches=${PATCHES:-/dev/null}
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
# A shell that only names the command in its text (a watcher of another session) is no build: shells do not count (BIM's rule).
idle() { ps -axo comm=,command= | awk '$1 !~ /sh$/' | grep -qE 'script[.]ts components describe' && fail "a component build is running"; return 0; }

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
  grep -a '^\[membership\] {' "$G/cycle-membership.log" | grep -v '"kind":"order"' | grep -vE '🧬️mutations/(🚪️door|🧭️selection|🧺️bulk)' && fail "membership"
  # 📌️ The unmounted door, selection and bulk mutation crates are missing from the energy model workspace in live too; no crate of the component depends on them.
  say "source closure"
  repo tools exec --light bun -- "$T/source-closure-check.ts" "$root" >"$G/cycle-closure.log" 2>&1 || fail "source closure, see $G/cycle-closure.log"
  grep -a '^\[closure\]' "$G/cycle-closure.log" | tail -3
  grep -aq '^\[closure\] .* 0 failure' "$G/cycle-closure.log" || fail "source closure, see $G/cycle-closure.log"
  dir=$root
  say "prepared $dir"
}

component() {
  idle
  # 📌️ A cargo pass needs maximumWorkspaceBytes (4 GiB) and a 256 MiB margin free on the image before it starts.
  MIN_IMAGE_MIB=${ENERGY_FLOOR_MIB:-4400}
  room
  tooling
  log="$G/components-$(next components).log"
  say "describing energy from $dir, log $log"
  watch component
  sh "$T/snapshot-build.sh" "$log" "$dir"
  code=$?
  unwatch component
  [ $code = 0 ] || fail "component build, see $log"
  python3 -I "$T/component-collect.py" "$dir" "$HOME/.frz/energy-component-$name" "$HOME/.frz/energy-symbols-$name" "${SYMBOLS_GIB:-1}" || fail "collecting the component"
  say "component ready in $HOME/.frz/energy-component-$name"
}

case $step in
  prepare) prepare ;;
  component) component ;;
  *) fail "unknown step $step" ;;
esac
