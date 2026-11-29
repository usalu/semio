#!/bin/zsh
# usage (cwd = checkout): prove.sh <tag>   takes a proof slot, builds the overlay of SP/H241 stage+extra, runs its test files on idle workers (retrying), frees the slot, deletes the proof folder
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
G="$T/wave-1127/🗑️generated/H241"; mkdir -p "$G"; tag=$1
slot=""
for round in {1..720}; do
  for n in 1 2 3 4; do
    d="$T/wave-1127/proof-slots/slot-$n"
    if [ -d "$d" ] && [ -f "$d/owner" ]; then age=$(( $(date +%s) - $(sed -n 2p "$d/owner") )); [ "$age" -gt 1800 ] && rm -rf "$d"; fi
    if mkdir "$d" 2>/dev/null; then print -r -- H241 > "$d/owner"; date +%s >> "$d/owner"; slot=$d; break; fi
  done
  [ -n "$slot" ] && break
  sleep 5
done
[ -z "$slot" ] && { echo noslot > "$G/$tag.done"; exit 1; }
trap 'rm -rf "$slot"; rm -rf "$T/🧰️scripts/H241/proof"' EXIT
python3 "$T/🧰️scripts/H241/make-proof.py" "$T/🧰️scripts/H241/proof" "$SP/H241/stage" > "$G/$tag.all" || exit 1
OV=$(for f in $(cat "$G/$tag.all"); do [ -f "$(dirname "$f")/🐍️.py" ] && echo "$f"; done | head -1); PRX="/Users/ueli/Documents/semio/$(dirname "$OV")"
sed -i '' -e "s#join(here,\"🐍️.py\")#\"$PRX/🐍️.py\"#" -e "s#join(here,\"🔣️.json\")\]#\"$PRX/🔣️.json\"]#" "/Users/ueli/Documents/semio/$OV"
if [ -n "$ONLY" ]; then grep -E "$ONLY" "$G/$tag.all" > "$G/$tag.files"; else cp "$G/$tag.all" "$G/$tag.files"; fi
sleep 35
"$T/🧰️scripts/H155/run-proof.sh" "$G/$tag.jsonl" 1500 "$G/$tag.files"
echo finished > "$G/$tag.done"
