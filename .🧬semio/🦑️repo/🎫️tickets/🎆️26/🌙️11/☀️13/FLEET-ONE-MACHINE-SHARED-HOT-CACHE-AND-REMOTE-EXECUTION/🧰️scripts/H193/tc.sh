#!/bin/zsh
# usage: tc.sh <run>: the real land typecheck of the cumulative merged tree on an idle worker. Takes the budget-table mutex (retries up to an hour), saves the table, runs H155's typecheck window, verifies the table is byte-identical and strictly ascending, releases the mutex. Output: G/<run>.json (+ .files, .out)
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
G=$T/wave-1127/🗑️generated/H193; run=$1; M=$T/wave-1127/proof-slots/budget-table
TABLE="🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🔣️.json"
got=""
for attempt in $(seq 1 60); do
  if mkdir "$M" 2>/dev/null; then got=1; break; fi
  age=$(( $(date +%s) - $(tail -1 "$M/owner" 2>/dev/null || echo 0) ))
  [ $age -gt 1200 ] && { echo "stale mutex (owner $(head -1 "$M/owner" 2>/dev/null)): not taken over by script" > "$G/$run.finished"; }
  sleep 60
done
[ -z "$got" ] && { echo "no mutex" > "$G/$run.finished"; exit 2; }
printf 'H193\n%s\n' "$(date +%s)" > "$M/owner"
cp "$TABLE" "$SP/H193/budget-table.saved"
python3 "$T/🧰️scripts/H193/make-tcstage.py"
zsh "$T/🧰️scripts/H155/typecheck-window.sh" "$G/$run.json" "$SP/H193/tcstage"
cmp "$TABLE" "$SP/H193/budget-table.saved" && echo "table restored byte-identical" > "$G/$run.table" || { cp "$SP/H193/budget-table.saved" "$TABLE"; echo "table differed and was restored from the saved copy" > "$G/$run.table"; }
python3 - >> "$G/$run.table" <<'P'
import json
t=json.load(open("🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🔣️.json",encoding="utf8"))
paths=[row["path"] for row in t["files"]];print("strictly ascending:",all(a<b for a,b in zip(paths,paths[1:])),len(paths),"rows;","proof row left:",any("H155" in row.get("reason","") for row in t["files"]))
P
rm -r "$M"
echo finished > "$G/$run.finished"
