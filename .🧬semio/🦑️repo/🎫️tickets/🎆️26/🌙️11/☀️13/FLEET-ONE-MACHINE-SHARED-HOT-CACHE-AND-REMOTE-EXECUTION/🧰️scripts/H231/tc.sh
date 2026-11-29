#!/bin/zsh
# usage (cwd = checkout): tc.sh <tag>   proof slot, budget-table mutex, stage-restricted land typecheck of SP/H231/stage on idle workers, table restored byte-identical, mutex and slot freed
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
G="$T/wave-1127/🗑️generated/H231"; mkdir -p "$G"; tag=$1
TABLE="🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🔣️.json"
slot=""
for round in {1..720}; do
  for n in 1 2 3 4; do
    d="$T/wave-1127/proof-slots/slot-$n"
    if [ -d "$d" ] && [ -f "$d/owner" ]; then age=$(( $(date +%s) - $(sed -n 2p "$d/owner") )); [ "$age" -gt 1800 ] && rm -rf "$d"; fi
    if mkdir "$d" 2>/dev/null; then print -r -- H231 > "$d/owner"; date +%s >> "$d/owner"; slot=$d; break; fi
  done
  [ -n "$slot" ] && break
  sleep 5
done
[ -z "$slot" ] && { echo noslot > "$G/$tag.done"; exit 1; }
mutex=""
for round in {1..720}; do
  m="$T/wave-1127/proof-slots/budget-table"
  if [ -d "$m" ] && [ -f "$m/owner" ]; then age=$(( $(date +%s) - $(sed -n 2p "$m/owner") )); [ "$age" -gt 1200 ] && { echo "stale mutex of $(sed -n 1p "$m/owner")" >> "$G/$tag.log"; rm -rf "$m"; }; fi
  if mkdir "$m" 2>/dev/null; then print -r -- H231 > "$m/owner"; date +%s >> "$m/owner"; mutex=$m; break; fi
  sleep 5
done
[ -z "$mutex" ] && { rm -rf "$slot"; echo nomutex > "$G/$tag.done"; exit 1; }
cp "$TABLE" "$G/$tag.table.orig"
file=""
cleanup() { [ -n "$file" ] && python3 "$T/🧰️scripts/H155/budget-window.py" remove "$file" >> "$G/$tag.log" 2>&1; cmp -s "$TABLE" "$G/$tag.table.orig" && echo "table byte-identical" >> "$G/$tag.log" || { echo "table differs, restoring" >> "$G/$tag.log"; cp "$G/$tag.table.orig" "$TABLE"; cmp -s "$TABLE" "$G/$tag.table.orig" && echo restored >> "$G/$tag.log"; }; python3 -c "
import json,sys
d=json.load(open(sys.argv[1],encoding='utf8'));p=[r['path'] for r in d['files']]
print('paths strictly ascending' if all(a<b for a,b in zip(p,p[1:])) else 'PATHS OUT OF ORDER')" "$TABLE" >> "$G/$tag.log"; rm -rf "$mutex" "$slot" "$T/🧰️scripts/H231/proof-tc"; }
trap cleanup EXIT
file=$(python3 "$T/🧰️scripts/H155/make-typecheck-proof.py" "$T/🧰️scripts/H231/proof-tc" "$SP/H225/stage") || exit 1
print -r -- "$file" > "$G/$tag.files"
python3 "$T/🧰️scripts/H155/budget-window.py" add "$file" || { file=""; exit 1; }
sleep 25
"$T/🧰️scripts/H155/run-proof.sh" "$G/$tag.jsonl" 3000 "$G/$tag.files"
echo finished > "$G/$tag.done"
