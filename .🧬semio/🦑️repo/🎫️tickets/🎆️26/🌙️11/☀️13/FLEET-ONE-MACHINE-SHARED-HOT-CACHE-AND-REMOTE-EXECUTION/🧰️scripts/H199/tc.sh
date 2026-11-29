#!/bin/zsh
# usage (cwd = checkout): tc.sh <out-prefix> <stage-dir>...: takes a proof slot and the budget-table mutex, runs the cumulative typecheck window of the stages, releases both
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"
out=$1; shift
slot=""
for i in $(seq 1 90); do
  for n in 1 2 3 4; do
    if [ -d "$P/slot-$n" ] && [ $(( $(date +%s) - $(sed -n 2p "$P/slot-$n/owner" 2>/dev/null || date +%s) )) -gt 1800 ]; then rm -r "$P/slot-$n"; fi
    mkdir "$P/slot-$n" 2>/dev/null && { slot=$n; break; }
  done
  [ -n "$slot" ] && break; sleep 60
done
[ -z "$slot" ] && { echo noslot > "$out.status"; exit 1; }
printf 'H199\n%s\n' $(date +%s) > "$P/slot-$slot/owner"
for i in $(seq 1 60); do mkdir "$P/budget-table" 2>/dev/null && { printf 'H199\n%s\n' $(date +%s) > "$P/budget-table/owner"; break; }; sleep 60; done
[ -f "$P/budget-table/owner" ] && [ "$(head -1 $P/budget-table/owner)" = H199 ] || { rm -r "$P/slot-$slot"; echo nomutex > "$out.status"; exit 1; }
ATTEMPTS=8 PAR=1 zsh "$T/🧰️scripts/H172/typecheck-window.sh" "$out" "$@"
cat "$out.budget-check" 2>/dev/null
rm -r "$P/budget-table"; rm -r "$P/slot-$slot"; echo done > "$out.status"
