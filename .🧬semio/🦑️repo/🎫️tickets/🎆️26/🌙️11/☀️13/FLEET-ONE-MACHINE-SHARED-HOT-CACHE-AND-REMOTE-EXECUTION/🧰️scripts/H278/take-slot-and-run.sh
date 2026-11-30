#!/bin/zsh
# usage (cwd = checkout): take-slot-and-run.sh <label> <command...>   waits for a free proof slot (1..6, stale after 30 min), runs the command, always removes the slot
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"
label=$1; shift
for attempt in {1..700}; do
  for n in 1 2 3 4 5 6; do
    slot="$P/slot-$n"
    if [ -d "$slot" ]; then
      since=$(sed -n 2p "$slot/owner" 2>/dev/null); now=$(date +%s)
      if [ -n "$since" ] && [ $((now-since)) -gt 1800 ]; then rm -r "$slot" 2>/dev/null; fi
    fi
    if mkdir "$slot" 2>/dev/null; then
      { echo H278; date +%s; } > "$slot/owner"
      echo "slot-$n taken $(date +%s)" > "$T/wave-1127/🗑️generated/H278/$label.slot"
      trap 'rm -r "$slot" 2>/dev/null' EXIT INT TERM
      "$@"
      exit $?
    fi
  done
  sleep 5
done
echo "no slot after an hour" > "$T/wave-1127/🗑️generated/H278/$label.slot"; exit 1
