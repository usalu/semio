#!/bin/zsh
# usage (cwd = checkout): prove.sh <jsonl> <budget-seconds> <files-list>: takes a proof slot (waits up to an hour, stale after 30 min), runs the listed proof test files on idle workers (parallelism 2), releases the slot
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"
for i in $(seq 1 70); do
  for n in 1 2 3 4; do
    slot="$P/slot-$n"
    if [ -d "$slot" ]; then since=$(sed -n 2p "$slot/owner" 2>/dev/null); now=$(date +%s); if [ -n "$since" ] && [ $((now-since)) -gt 1800 ]; then rm -r "$slot" 2>/dev/null; fi; fi
    if mkdir "$slot" 2>/dev/null; then
      printf 'H196\n%s\n' $(date +%s) > "$slot/owner"
      ATTEMPTS=${ATTEMPTS:-4} PAR=2 zsh "$T/🧰️scripts/H189/run-proof.sh" "$1" "$2" "$3"
      rm -r "$slot"; echo released $n > "$1.slot"; exit 0
    fi
  done
  sleep 60
done
echo noslot > "$1.slot"
