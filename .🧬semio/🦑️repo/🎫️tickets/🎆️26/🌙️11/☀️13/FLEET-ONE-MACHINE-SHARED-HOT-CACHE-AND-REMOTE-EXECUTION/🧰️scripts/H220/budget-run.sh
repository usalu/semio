#!/bin/zsh
# usage (cwd = checkout): budget-run.sh <out-prefix> <budget-s> <files-list>: takes a proof slot and the budget-table mutex, declares the 8000 MB peak of each listed proof test file in the live file-budgets table, runs them on idle workers, removes every declaration, checks the table byte-identical, releases both
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"
out=$1; budget=$2; list=$3
slot=""
for i in $(seq 1 90); do
  for n in 1 2 3 4; do mkdir "$P/slot-$n" 2>/dev/null && { slot=$n; break; }; done
  [ -n "$slot" ] && break; sleep 60
done
[ -z "$slot" ] && { echo noslot > "$out.status"; exit 1; }
printf 'H220\n%s\n' $(date +%s) > "$P/slot-$slot/owner"
for i in $(seq 1 60); do mkdir "$P/budget-table" 2>/dev/null && { printf 'H220\n%s\n' $(date +%s) > "$P/budget-table/owner"; break; }; sleep 60; done
[ -f "$P/budget-table/owner" ] && [ "$(head -1 $P/budget-table/owner)" = H220 ] || { rm -r "$P/slot-$slot"; echo nomutex > "$out.status"; exit 1; }
TABLE="🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🔣️.json"
cp "$TABLE" "$out.budget-original"
while read -r f; do python3 "$T/🧰️scripts/H220/budget-window.py" add "$f"; done < <(sort -r "$list")
sleep 45
ATTEMPTS=6 PAR=1 zsh "$T/🧰️scripts/H220/run-proof.sh" "$out" "$budget" "$list"
while read -r f; do python3 "$T/🧰️scripts/H220/budget-window.py" remove "$f"; done < "$list"
cmp "$out.budget-original" "$TABLE" && echo budget-restored-identical > "$out.budget-check" || echo BUDGET-DIFFERS > "$out.budget-check"
python3 -c "
import json;d=json.load(open('$TABLE'));p=[r['path'] for r in d['files']];print('ordered',p==sorted(p))" >> "$out.budget-check"
rm -r "$P/budget-table"; rm -r "$P/slot-$slot"; echo done > "$out.status"
