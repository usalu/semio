#!/bin/zsh
# usage: run-files.sh <run> <filelist> [parallel]: takes a proof slot (retries up to an hour), waits for the replica, offloads every listed test file (retries), writes G/<run>-<n>.json, releases the slot and removes the overlay folder of the run when REMOVE=1
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
G=$T/wave-1127/🗑️generated/H275; run=$1; list=$2; par=${3:-2}
slot=""
for attempt in $(seq 1 ${SLOTTRIES:-60}); do
  for n in 1 2 3 4 5 6; do
    d="$T/wave-1127/proof-slots/slot-$n"
    if mkdir "$d" 2>/dev/null; then slot=$d; break 2; fi
    stamp=$(grep -Eo "[0-9]{10}" "$d/owner" 2>/dev/null | tail -1); age=$(( $(date +%s) - ${stamp:-0} ))
    if [ $age -gt 1800 ]; then rm -r "$d"; if mkdir "$d" 2>/dev/null; then slot=$d; break 2; fi; fi
  done
  sleep 60
done
[ -z "$slot" ] && { echo "no slot" > "$G/$run.finished"; exit 2; }
printf 'H275\n%s\n' "$(date +%s)" > "$slot/owner"
trap 'rm -r "$slot"' EXIT
sleep ${WAIT:-45}
k=0; i=0
for f in $(cat "$list"); do
  i=$((i+1))
  zsh "$T/🧰️scripts/H173/retry-offload.sh" "$f" "$G/$run-$i.json" ${ATTEMPTS:-40} &
  k=$((k+1)); [ $((k%par)) -eq 0 ] && wait
done
wait
echo finished > "$G/$run.finished"
