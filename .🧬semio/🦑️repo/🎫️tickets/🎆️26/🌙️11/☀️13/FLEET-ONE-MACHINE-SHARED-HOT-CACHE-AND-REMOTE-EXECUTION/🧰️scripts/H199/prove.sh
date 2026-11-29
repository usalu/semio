#!/bin/zsh
# usage (cwd = checkout): prove.sh <out.jsonl> <budget-seconds> <files-list> : waits for a proof slot (stale after 30 min), runs the listed proof test files on idle workers through the production remote port (parallelism 2), releases the slot
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"; out=$1; budget=$2; list=$3; slot=""
for try in $(seq 1 120); do
  for n in 1 2 3 4; do
    if [ -d "$P/slot-$n" ] && [ $(( $(date +%s) - $(sed -n 2p "$P/slot-$n/owner" 2>/dev/null || date +%s) )) -gt 1800 ]; then rm -r "$P/slot-$n"; fi
    if mkdir "$P/slot-$n" 2>/dev/null; then slot=$n; break; fi
  done
  [ -n "$slot" ] && break; sleep 60
done
[ -z "$slot" ] && { echo noslot > "$out.status"; exit 3; }
printf 'H199\n%s\n' "$(date +%s)" > "$P/slot-$slot/owner"
echo "slot $slot taken $(date +%s)" > "$out.status"
sleep 35
PAR=${PAR:-2} ATTEMPTS=${ATTEMPTS:-12} zsh "$T/🧰️scripts/H199/run-proof.sh" "$out" "$budget" "$list"
rm -r "$P/slot-$slot"
echo "done $(date +%s)" >> "$out.status"
