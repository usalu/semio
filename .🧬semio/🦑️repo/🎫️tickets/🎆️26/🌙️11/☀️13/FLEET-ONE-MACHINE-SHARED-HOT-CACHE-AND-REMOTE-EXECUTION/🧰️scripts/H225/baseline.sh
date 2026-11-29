#!/bin/zsh
# usage (cwd = checkout): baseline.sh <tag> <live-test-file>...   same slot logic, runs the named LIVE test files (no overlay) on idle workers
# (prove.sh: <tag>   takes a proof slot, builds the overlay of SP/H225 stage+extra, runs its test files on idle workers (retrying), frees the slot, deletes the proof folder
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
G="$T/wave-1127/🗑️generated/H225"; mkdir -p "$G"; tag=$1; shift
slot=""
for round in {1..720}; do
  for n in 1 2 3 4; do
    d="$T/wave-1127/proof-slots/slot-$n"
    if [ -d "$d" ] && [ -f "$d/owner" ]; then age=$(( $(date +%s) - $(sed -n 2p "$d/owner") )); [ "$age" -gt 1800 ] && rm -rf "$d"; fi
    if mkdir "$d" 2>/dev/null; then print -r -- H225 > "$d/owner"; date +%s >> "$d/owner"; slot=$d; break; fi
  done
  [ -n "$slot" ] && break
  sleep 5
done
[ -z "$slot" ] && { echo noslot > "$G/$tag.done"; exit 1; }
trap 'rm -rf "$slot"' EXIT
printf '%s\n' "$@" > "$G/$tag.files"
sleep 5
"$T/🧰️scripts/H155/run-proof.sh" "$G/$tag.jsonl" 900 "$G/$tag.files"
echo finished > "$G/$tag.done"
