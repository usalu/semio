#!/bin/bash
# 🚦️ Releases the gateway test rows of the merged tree once every gateway crate of a round was checked in that run: bash fleet-view-rows.sh <round>. A red gateway leaves the rows on hold.
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"; F=".cache/f/remote-operations/day/crates-$1-a/cargo.log"; H="$G/editors/fleet-hold.txt"
until [ -s "$F" ]; do sleep 5; done; sleep 3
R="$(python3 "$T/fleet-checked.py" "$F" "$(cat "$G/fleet/view-a.txt")")"; echo "$R" | cut -c1-300
grep -q '^build succeeded' <<<"$R" && grep -qE '^missing 0' <<<"$R" && grep -qE '^reused 0' <<<"$R" || { echo "the gateway of $1 is not proven, its rows stay on hold $(date +%T)"; exit 1; }
rows=(prebuilt-components-fleet gwtest-interpreter-core-laws-fleet gwtest-interpreter-instance-fleet gwtest-interpreter-runtime-fleet gwtest-store-sync-native-fleet gwtest-mcp-fleet gwtest-plugin-runtime-fleet)
grep -vxF "$(printf '%s\n' "${rows[@]}")" "$H" > "$H.new"; mv "$H.new" "$H"; echo "the gateway of $1 compiles, its rows go $(date +%T)"
FLEET_ALL="g1-m20 g1-m17 g1-m22 g1-m15 g1-m18 g1-m07 g1-m11 g1-m02 g1-m16 g1-m21" FLEET_PAUSE=5 FLEET_AFTER="$G/fleet/crates-$1-hot.log" exec python3 "$T/fleet-fill.py" 2 "${rows[@]}"
