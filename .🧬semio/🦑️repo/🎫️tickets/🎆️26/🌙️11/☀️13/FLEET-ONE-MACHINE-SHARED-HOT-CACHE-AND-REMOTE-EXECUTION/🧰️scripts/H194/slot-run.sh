#!/bin/zsh
# usage (cwd = checkout): slot-run.sh <out.jsonl> <budget> <files-list>: waits for a proof slot (up to 60 min), runs the proof on idle workers, releases the slot
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"
for i in $(seq 1 60); do
  for n in 1 2 3 4; do
    if mkdir "$P/slot-$n" 2>/dev/null; then
      printf 'H194\n%s\n' $(date +%s) > "$P/slot-$n/owner"
      ATTEMPTS=${ATTEMPTS:-3} PAR=2 zsh "$T/🧰️scripts/H194/run-proof.sh" "$1" "$2" "$3"
      rm -r "$P/slot-$n"; echo released $n > "$1.slot"; exit 0
    fi
  done
  sleep 60
done
echo noslot > "$1.slot"
