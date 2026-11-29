#!/bin/zsh
# usage (cwd = checkout): remote-check.sh <out> <tool-stage> <stage> : takes a proof slot, runs the fleet gate check of <stage> with the land tool of <tool-stage> on idle workers, releases the slot
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"
out=$1; shift
slot=""
for i in $(seq 1 90); do
  for n in 1 2 3 4; do mkdir "$P/slot-$n" 2>/dev/null && { slot=$n; break; }; done
  [ -n "$slot" ] && break; sleep 60
done
[ -z "$slot" ] && { echo noslot > "$out.status"; exit 1; }
printf 'H189\n%s\n' $(date +%s) > "$P/slot-$slot/owner"
start=$(date +%s)
SEMIO_WORKSPACE_ROOT=$PWD SEMIO_LAND_LANE=H189 bun "$T/🧰️scripts/H142/remote-check.ts" "$@" --lane H189 > "$out" 2>&1
echo "exit $? wall $(( $(date +%s) - start )) s" > "$out.status"
rm -r "$P/slot-$slot"
