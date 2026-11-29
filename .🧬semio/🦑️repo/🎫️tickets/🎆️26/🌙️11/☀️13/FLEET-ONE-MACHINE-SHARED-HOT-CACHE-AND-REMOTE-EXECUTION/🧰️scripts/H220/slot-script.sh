#!/bin/zsh
# usage (cwd = checkout): slot-script.sh <out-file> <command...>: waits for a proof slot, runs the command with its output in <out-file>, releases the slot
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"
out=$1; shift
for i in $(seq 1 90); do
  for n in 1 2 3 4; do
    if mkdir "$P/slot-$n" 2>/dev/null; then
      printf 'H220\n%s\n' $(date +%s) > "$P/slot-$n/owner"
      "$@" > "$out" 2>&1; echo "exit $?" >> "$out"
      rm -r "$P/slot-$n"; exit 0
    fi
  done
  sleep 60
done
echo noslot > "$out"
