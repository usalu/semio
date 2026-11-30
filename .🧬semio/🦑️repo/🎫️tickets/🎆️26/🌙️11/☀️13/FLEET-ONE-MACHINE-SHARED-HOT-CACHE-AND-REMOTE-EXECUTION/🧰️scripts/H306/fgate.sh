#!/bin/zsh
# usage (cwd = checkout): fgate.sh <out.json> <stage|none> <tests|typecheck> <list-file|-> : takes a proof slot (stale after 30 min) for each attempt, runs the gate on idle workers through fleet-gate.ts and repeats while no worker is free (at most 60 attempts); prints the final exit code in <out.json>.exit
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"; out=$1; stage=$2; kind=$3; list=$4
if [ "$list" = "-" ]; then paths=(-); else paths=("${(@f)$(cat "$list")}"); fi
for attempt in $(seq 1 ${ATT:-5}); do
  slot=""
  for n in 6 5 4 3 2 1; do
    if [ -d "$P/slot-$n" ] && [ $(( $(date +%s) - $(sed -n 2p "$P/slot-$n/owner" 2>/dev/null || date +%s) )) -gt 1800 ]; then rm -r "$P/slot-$n"; fi
    if mkdir "$P/slot-$n" 2>/dev/null; then slot=$n; break; fi
  done
  if [ -z "$slot" ]; then sleep 60; continue; fi
  printf 'H306\n%s\n' "$(date +%s)" > "$P/slot-$slot/owner"
  bun "$T/🧰️scripts/H288/fleet-gate.ts" "$stage" "$kind" "$out" "${paths[@]}" > "$out.log" 2>&1; code=$?
  rm -r "$P/slot-$slot"
  echo $code > "$out.exit"
  [ $code -ne 3 ] && [ $code -ne 2 ] && break
  sleep 90
done
