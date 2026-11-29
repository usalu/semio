#!/bin/zsh
# usage (cwd = checkout): gate.sh <out> <tool-stage> <stage> [repo land check options] : waits for a proof slot (stale after 30 min), runs the fleet gate check of <stage> (land tool of <tool-stage>) on idle workers, releases the slot
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"; out=$1; shift; slot=""
for try in $(seq 1 180); do
  for n in 1 2 3 4; do
    if [ -d "$P/slot-$n" ] && [ $(( $(date +%s) - $(sed -n 2p "$P/slot-$n/owner" 2>/dev/null || date +%s) )) -gt 1800 ]; then rm -r "$P/slot-$n"; fi
    if mkdir "$P/slot-$n" 2>/dev/null; then slot=$n; break; fi
  done
  [ -n "$slot" ] && break; sleep 60
done
[ -z "$slot" ] && { echo noslot > "$out.status"; exit 3; }
printf 'H199\n%s\n' "$(date +%s)" > "$P/slot-$slot/owner"
start=$(date +%s)
SEMIO_WORKSPACE_ROOT=$PWD SEMIO_LAND_LANE=H199 bun "$T/🧰️scripts/H142/remote-check.ts" "$@" --lane H199 > "$out" 2>&1
echo "exit $? wall $(( $(date +%s) - start )) s slot $slot" > "$out.status"
rm -r "$P/slot-$slot"
