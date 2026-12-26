#!/bin/bash
# 🗒️ Type-checks the unit tests of note from a fresh copy of live-next on g1-m02: bash fleet-note-tests.sh <name>. Ends the run as soon as Cargo starts to download, because loading new external crates on a worker is the user's decision; before the copy fleet-needs.ts must name no unknown crate.
T="$(cd "$(dirname "$0")" && pwd)"; N="$1"; L="$T/🗑️generated/fleet/crates-$N.log"; cd "$T/../../../../../../.." || exit 1
~/Library/Caches/semio/runtimes/bun/*/bun "$T/fleet-needs.ts" | tee /dev/stderr | grep -q 'unknown to hub and root 0 ' || { echo "unknown external crates: not sent"; exit 1; }
WORKERS="g1-m02 g1-m18" TESTS=1 bash "$T/fleet-crates.sh" "$N" ✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note native semio-s-artifact-note-note-unit-tests &
run=$!
while kill -0 $run 2>/dev/null; do
  if grep -aqE '^ *(Downloading crates|Downloaded )' "$L" 2>/dev/null; then
    echo "download seen, stopping: $(grep -aE -m3 '^ *(Downloading|Downloaded) ' "$L" | tr '\n' ' ')"
    for p in $(pgrep -f "crates-$N "); do ps -o command= -ww -p "$p" | grep -q 'cargo carried' && kill -INT "$p"; done; break
  fi; sleep 1
done; wait $run
