#!/bin/zsh
# usage (cwd = checkout): slot-prove.sh <jsonl> <budget-seconds> <files-list>   takes a proof slot (retrying up to an hour), proves the stage tests on workers, frees the slot
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
P="$T/wave-1127/proof-slots"; mine=""
for round in {1..60}; do
  for n in 1 2 3 4; do
    d="$P/slot-$n"
    if [ -d "$d" ]; then
      at=$(cat "$d/owner" 2>/dev/null | tail -1); [ -n "$at" ] && [ $(( $(date +%s) - at )) -gt 1800 ] && rm -r "$d"
    fi
    if mkdir "$d" 2>/dev/null; then print -l H226 $(date +%s) > "$d/owner"; mine=$d; break; fi
  done
  [ -n "$mine" ] && break; sleep 60
done
[ -z "$mine" ] && { echo "no slot"; exit 2; }
echo "slot $mine" 
"$T/🧰️scripts/H155/run-proof.sh" "$1" "$2" "$3"
rm -r "$mine"
