#!/bin/bash
# 🚚️ The trimmed next capture in one script: procedural (builds the emitter first), brep, draw, math, then the four engines. Each module is
# copied to keep-modules-1227/<name>-new2 with bridge and host shim rendered from the capture. Finished stages are recorded per capture, so a
# stopped or failed run resumes with the same command. It never parks or removes another session's lane and never stops a service.
# Usage: next-capture.sh plan [<capture>] | seal | build [<capture>] | stop
# ONLY=<component> builds that module alone (the interim: ONLY=procedural). (seal and build only on the coordinator's word; MEMORY=1664 is the base grant, the pass asks for the rest itself)
set -u
ticket="$(cd "$(dirname "$0")" && pwd)"; self="$ticket/next-capture.sh"; root="$(cd "$ticket/../../../../../../.." && pwd)"
generated="$ticket/🗑️generated"; mkdir -p "$generated"; image="$HOME/.l/3f08/x/p-16c1dec9/m"; keep="$HOME/.l/3f08/keep-modules-1227"
modules="$root/.cache/b/p/m/browser/prototype/modules"; record="$ticket/second-build/release27-sealed.txt"; stop="$generated/next.stop"; pidfile="$generated/next.pid"
bun="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
note() { echo "- $(date +%H:%M) $(date +%d) Dec next-capture: $*" | tee -a "$ticket/coordination-1222.md"; }
die() { note "STOPPED: $*"; exit 1; }
image_free() { df -m "$image" | awk 'NR>1{print $4}'; }
disk_free() { df -g "$HOME" | awk 'NR>1{print $4}'; }
tree() { local child; for child in $(pgrep -P "$1"); do tree "$child"; done; echo "$1"; }
channel_of() { sed -nE 's/^export const APP_CHANNEL_VERSION = ([0-9]+);.*/\1/p' "$1/🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts"; }
# component:crate:module folder:image MiB free wanted before the stage (the storage gate asks predicted size plus 2 GB)
stages=("procedural:semio-hub-procedural-component:🌀️procedural:8700" "flow-extension-brep:semio-s-plugin-flow-brep-component:🧊️flow-extension-brep:6500"
  "flow-extension-draw:semio-s-plugin-flow-draw-component:🎨️flow-extension-draw:6000" "flow-extension-math:semio-s-plugin-flow-math-component:🧮️flow-extension-math:6000")
engines=(flow surface editor node-graph)

check() {
  [ -f "$capture/.snapshot.rows" ] || die "no sealed capture at $capture"
  channel="$(channel_of "$capture")"; [ -n "$channel" ] || die "the capture names no app channel"
  local entry
  for entry in 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/📋️plan/🟦️.ts 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts"; do
    (cd "$root" && "$bun" build "$entry" --target=bun --outdir="${TMPDIR:-/tmp}/next-load" > /dev/null 2>&1) || die "live tooling does not load: $entry"
  done
}

guards() {
  (cd "$ticket" && RUN_PATTERN='next-capture\.sh build' exec nohup bash disk-pause.sh 12 >> "$generated/disk-pause.out" 2>&1 &)
  (cd "$ticket" && RUN_PATTERN='next-capture\.sh build' exec nohup bash prioritize-ours.sh >> "$generated/prioritize.out" 2>&1 &)
}

module() { # <component> <crate> <folder> <wanted MiB>
  local name="$1" crate="$2" folder="$3" wanted="$4" log="$generated/next-$id-$1.log" copy="$keep/$1-new2" started lane
  grep -qx "$name" "$done_list" && { echo "done already: $name"; return 0; }
  [ ! -e "$stop" ] || die "stop requested before $name"
  [ "$(disk_free)" -ge 16 ] || die "less than 16 GiB free on the host disk before $name"
  [ "$(image_free)" -ge "$wanted" ] || [ -n "${FORCE_IMAGE:-}" ] || die "compiler image has $(image_free) MiB free, $name wants $wanted (FORCE_IMAGE=1 to try anyway)"
  note "$name: start, image $(image_free) MiB free"; started="$(mktemp)"
  RUN_PATTERN='next-capture\.sh build' nohup bash "$ticket/squeeze-loop.sh" "$crate" >> "$generated/squeeze-loop.out" 2>&1 & squeezer=$!
  MEMORY="${MEMORY:-1664}" OFFLOAD=auto ATTEMPTS="${ATTEMPTS:-1}" bash "$ticket/describe-group.sh" "$log" "$name" --facet browser; local status=$?
  kill "$squeezer" 2>/dev/null
  [ $status = 0 ] || die "$name failed with $status (see $log); rerun resumes from the finished units"
  [ "$modules/$folder/🧾️receipt.json" -nt "$started" ] || die "$name ended 0 but $folder holds no new receipt"; rm -f "$started"
  rm -rf "$copy"; cp -c -R -p "$modules/$folder" "$copy" || die "copy of $name failed"
  "$bun" "$ticket/bridge-from-capture.ts" "$capture" "$copy" --write || die "$name: host files could not be rendered from the capture"
  local host; host="$(sed -nE 's/^const HOST_CHANNEL = ([0-9]+);.*/\1/p' "$copy/🌉️bridge.js")"
  [ "$host" = "$channel" ] || die "$name: bridge HOST_CHANNEL ${host:-missing} differs from the capture's channel $channel"
  local wasm; wasm="$(ls -S "$copy"/*.core.wasm | head -1)"
  note "$name PACKAGED: $copy, channel $host, $(stat -f %z "$wasm") B, sha256 $(shasum -a 256 "$wasm" | cut -c1-16)"
  echo "$name" >> "$done_list"
  for lane in "$image"/u/l/p*; do grep -q "\"crates\":\[\"$crate\"\]" "$lane/lane.json" 2>/dev/null && ! ps -axo command | grep -v grep | grep -q "${lane##*/}" && rm -rf "$lane"; done
}

case "${1:-plan}" in
  stop)
    : > "$stop"; [ -f "$pidfile" ] && kill $(tree "$(cat "$pidfile")") 2>/dev/null; note "stop requested; finished units and stages are kept" ;;
  seal)
    KEEP=0 NEXT="$HOME/.l/3f08/release27" FIRST="${FIRST:-$(cat "$record")}" LOCKS=none RECORD=release27-sealed.txt repo capacity run --memory=1024 --cpu=2 -- python3 "$ticket/second-build/base27.py" || die "seal failed"
    capture="$(cat "$record")"; nohup bash "$ticket/hold-copy.sh" "$capture" > /dev/null 2>&1 & note "SEALED ${capture##*/} (held)" ;;
  plan|build)
    capture="${2:-$(cat "$record")}"; id="${capture##*/}"; done_list="$generated/next-$id.done"; touch "$done_list"; check
    echo "capture $id, channel $channel, image $(image_free) MiB free, disk $(disk_free) GiB free"
    for stage in "${stages[@]}"; do IFS=: read -r name crate folder wanted <<< "$stage"; echo "  $name: $(grep -qx "$name" "$done_list" && echo done || echo "to build, wants $wanted MiB image")"; done
    for engine in "${engines[@]}"; do echo "  engine $engine: $(grep -qx "engine-$engine" "$done_list" && echo done || echo to build)"; done
    [ "$1" = build ] || exit 0
    if [ "$(ps -o command= -p "$(cat "$pidfile" 2>/dev/null || echo 0)" 2>/dev/null | grep -c next-capture)" != 0 ]; then echo "already running" >&2; exit 3; fi
    echo $$ > "$pidfile"; rm -f "$stop"; trap 'rm -f "$pidfile"; kill ${squeezer:-} 2>/dev/null' EXIT
    echo "$capture" > "$generated/snapshot-taken"; echo "$capture" > "$record"; : > "$generated/locks-resolved-$id"
    nohup bash "$ticket/hold-copy.sh" "$capture" > /dev/null 2>&1 &
    guards
    for stage in "${stages[@]}"; do IFS=: read -r name crate folder wanted <<< "$stage"; [ -z "${ONLY:-}" ] || [ "$ONLY" = "$name" ] || continue; module "$name" "$crate" "$folder" "$wanted"; done
    [ -z "${ONLY:-}" ] || { note "ONLY=$ONLY done on $id"; exit 0; }
    for engine in "${engines[@]}"; do
      grep -qx "engine-$engine" "$done_list" && continue
      [ ! -e "$stop" ] || die "stop requested before engine $engine"
      bash "$ticket/engines.sh" "$engine" | tee "$generated/next-engine.out"; grep -q "ENGINE $engine exit 0 " "$generated/next-engine.out" || die "engine $engine failed (see $generated/engine-$engine.log)"
      note "engine $engine built"; echo "engine-$engine" >> "$done_list"
    done
    note "ALL DONE on $id" ;;
  *) sed -n '2,6p' "$self" ;;
esac
