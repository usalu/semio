#!/bin/zsh
# usage (any cwd): prove.sh <run-name> <stage-dir-of-H180> : takes a proof slot (retries up to an hour), builds the overlay of stage-H122 + the given stage, waits for the replica, offloads every selected test file (parallelism 2, retries), writes G/<run>-<n>.json, removes slot and overlay
D="$(cd "$(dirname "$0")" && pwd)"; cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
G=$T/wave-1127/🗑️generated/H187; mkdir -p "$G"
run=$1; stage=$2
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"; U="$L/⚡️caching/🦀️cargo/🗃️unit-cache"; B="$L/🏗️build"
slot=""
for attempt in $(seq 1 60); do
  for n in 1 2 3 4; do
    d="$T/wave-1127/proof-slots/slot-$n"
    if mkdir "$d" 2>/dev/null; then slot=$d; break 2; fi
    age=$(( $(date +%s) - $(tail -1 "$d/owner" 2>/dev/null || echo 0) ))
    if [ $age -gt 1800 ]; then rm -r "$d"; if mkdir "$d" 2>/dev/null; then slot=$d; break 2; fi; fi
  done
  sleep 60
done
[ -z "$slot" ] && { echo "no slot" > "$G/$run.finished"; exit 2; }
printf 'H187\n%s\n' "$(date +%s)" > "$slot/owner"
trap 'rm -r "$slot"; rm -rf "$T/🧰️scripts/H187/proof/$run"' EXIT
extras=()
for e in $(cat "$D/also.txt"); do extras+=(--also "$e"); done
python3 "$D/make-proof.py" "$run" "$SP/H122/stage-H122/tree" "$SP/H175/stage/tree" "$stage/tree" "${extras[@]}" > "$G/$run.all" 2> "$G/$run.map"
python3 "$D/select.py" "$G/$run.all" "$G/$run.map" "$D/select.txt" > "$G/$run.files"
sleep 45
k=0; i=0
for f in $(cat "$G/$run.files"); do
  i=$((i+1))
  zsh "$T/🧰️scripts/H173/retry-offload.sh" "$f" "$G/$run-$i.json" 40 &
  k=$((k+1)); [ $((k%2)) -eq 0 ] && wait
done
wait
echo finished > "$G/$run.finished"
