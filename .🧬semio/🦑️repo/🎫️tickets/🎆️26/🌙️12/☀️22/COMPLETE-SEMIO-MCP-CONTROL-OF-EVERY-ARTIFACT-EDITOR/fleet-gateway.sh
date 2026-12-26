#!/bin/bash
# 🚪️ Checks only the gateway of the merged tree from a fresh copy, for a change that no plugin depends on: bash fleet-gateway.sh <round> [plugin crates of the hub that changed]. The copy's digest goes to gateway.digest, which the gateway rows use; view.digest and what runs from it stay as they are.
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated/fleet"; export FLEET_PAUSE=4 FLEET_DROPS=2; W="${FLEET_ALL:-g1-m15 g1-m02 g1-m21 g1-m11 g1-m18}"; day=.cache/f/remote-operations/day
WORKERS="$W" TESTS=1 bash "$T/fleet-crates.sh" "$1-a" . native "$(cat "$G/view-a.txt")" .cache/live-tree/view &
until D=$(grep -m1 -aoE 'source: sent.*--source=[0-9a-f]{64}' "$G/crates-$1-a.log" 2>/dev/null | grep -oE '[0-9a-f]{64}$') && [ -n "$D" ]; do sleep 2; done; echo "$D" > "$G/gateway.digest"; echo "copy $D $(date +%T)"
WORKERS="$W" TESTS=1 bash "$T/fleet-crates.sh" "$1-b" . native "$(cat "$G/view-b.txt")" "$D" &
[ -n "$2" ] && { WORKERS="$W" bash "$T/fleet-crates.sh" "$1-plugins" 🌎️hub wasm32-wasip2 "$2" "$D" & }
wait
[ -n "$2" ] && { echo "== plugins"; python3 "$T/fleet-checked.py" "$day/crates-$1-plugins/cargo.log" "$2"; }
for x in a b; do echo "== $x"; python3 "$T/fleet-checked.py" "$day/crates-$1-$x/cargo.log" "$(cat "$G/view-$x.txt")"; done; date +%T
