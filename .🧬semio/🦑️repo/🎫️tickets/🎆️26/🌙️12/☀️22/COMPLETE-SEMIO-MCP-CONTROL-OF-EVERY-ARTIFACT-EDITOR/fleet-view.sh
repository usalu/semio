#!/bin/bash
# 🏞️ Checks the merged tree .cache/live-tree/view from one copy: bash fleet-view.sh <round> [digest]. Without a digest it copies the folder, which must stay still until the line "copy". The gateway crates with their test programs and the plugin groups stand beside each other, newest foreign changes first, but at most three look for a machine at a time, so that few uploads run at once. A worker may reuse the build folder of live-next, so fleet-checked.py must confirm every green; the gateway group has the first claim.
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated/fleet"; R="$1"; S="${2:-.cache/live-tree/view}"; H=🌎️hub; A=wasm32-wasip2; export FLEET_PAUSE=4 FLEET_DROPS=2; read -ra ALL <<<"${FLEET_ALL:-g1-m21 g1-m16 g1-m02 g1-m15 g1-m20 g1-m17 g1-m22 g1-m18 g1-m11 g1-m07}"
settled() { tail -n 6 "$G/crates-$1.log" 2>/dev/null | grep -aqE '^\[.*(running on|returning)' || [ -s ".cache/f/remote-operations/day/crates-$1/cargo.log" ] || ! kill -0 "$2" 2>/dev/null; }
names=(); pids=(); turn=0
send() {
  while :; do local seeking=0 i; for i in "${!names[@]}"; do settled "${names[$i]}" "${pids[$i]}" || seeking=$((seeking+1)); done; [ $seeking -lt 3 ] && break; sleep 4; done
  local n="$R-$1" t="$2"; shift 2; rm -f "$G/crates-$n.log"; local w=("${ALL[@]:$turn}" "${ALL[@]:0:$turn}"); turn=$(((turn+1)%${#ALL[@]}))
  if [ "$t" = tests ]; then WORKERS="${w[*]}" TESTS=1 bash "$T/fleet-crates.sh" "$n" "$@" "$S" & else WORKERS="${w[*]}" bash "$T/fleet-crates.sh" "$n" "$@" "$S" & fi
  names+=("$n"); pids+=($!); echo "$n offered $(date +%T)"; sleep 15
}
send a tests . native "$(cat "$G/view-a.txt")"
if [ -z "$2" ]; then until D=$(grep -m1 -aoE 'source: sent.*--source=[0-9a-f]{64}' "$G/crates-$R-a.log" 2>/dev/null | grep -oE '[0-9a-f]{64}$') && [ -n "$D" ]; do kill -0 "${pids[0]}" 2>/dev/null || exit 1; sleep 3; done; S="$D"; echo "$S" > "$G/view.digest"; echo "copy $S $(date +%T)"; fi
export FLEET_AFTER="$G/crates-$R-a.log"
send hot lib $H $A "$(cat "$G/view-hot.txt")"
send one lib $H $A "$(cat "$G/view-one.txt")"
send two lib $H $A "$(cat "$G/view-two.txt")"
send b tests . native "$(cat "$G/view-b.txt")"
send map lib 🧰️framework native semio-framework-surface,semio-framework-surface-tiled-map,semio-framework-surface-tiled-map-model,semio-framework-surface-tiled-map-mvt
wait
