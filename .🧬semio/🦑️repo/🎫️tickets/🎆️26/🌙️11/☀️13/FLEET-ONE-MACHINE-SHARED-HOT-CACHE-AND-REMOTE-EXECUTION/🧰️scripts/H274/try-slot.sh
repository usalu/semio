#!/bin/zsh
# usage (cwd = checkout): try-slot.sh <out.jsonl> <budget> <files-list> ; polls for a proof slot for up to 8 min (exit 3 when none), runs the proof, releases the slot
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"
for i in $(seq 1 8); do
  for n in 1 2 3 4 5 6; do
    if mkdir "$P/slot-$n" 2>/dev/null; then
      printf 'H274\n%s\n' $(date +%s) > "$P/slot-$n/owner"
      ATTEMPTS=${ATTEMPTS:-2} PAR=2 zsh "$T/🧰️scripts/H274/run-proof.sh" "$1" "$2" "$3"
      rm -r "$P/slot-$n"; echo released $n; exit 0
    fi
  done
  sleep 60
done
exit 3
