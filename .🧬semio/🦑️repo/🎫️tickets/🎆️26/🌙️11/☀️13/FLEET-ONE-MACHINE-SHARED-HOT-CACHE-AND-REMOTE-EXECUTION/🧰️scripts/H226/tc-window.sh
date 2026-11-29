#!/bin/zsh
# usage (cwd = checkout): tc-window.sh <jsonl> <stage-dir>   takes a proof slot and the budget-table mutex, runs the stage-restricted land typecheck on a worker, restores the table byte-identical, frees both
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
P="$T/wave-1127/proof-slots"; TABLE="🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🔣️.json"
out=$1; shift; mine=""; mutex=""
for round in {1..900}; do
  for n in 1 2 3 4; do
    d="$P/slot-$n"
    if [ -d "$d" ]; then at=$(tail -1 "$d/owner" 2>/dev/null); [ -n "$at" ] && [ $(( $(date +%s) - at )) -gt 1800 ] && rm -r "$d"; fi
    if mkdir "$d" 2>/dev/null; then print -l H226 $(date +%s) > "$d/owner"; mine=$d; break; fi
  done
  [ -n "$mine" ] && break; sleep 4
done
[ -z "$mine" ] && { echo "no slot"; exit 2; }
for round in {1..1200}; do
  m="$P/budget-table"
  if [ -d "$m" ]; then at=$(tail -1 "$m/owner" 2>/dev/null); [ -n "$at" ] && [ $(( $(date +%s) - at )) -gt 1200 ] && true; fi
  if mkdir "$m" 2>/dev/null; then print -l H226 $(date +%s) > "$m/owner"; mutex=$m; break; fi
  sleep 3
done
[ -z "$mutex" ] && { rm -r "$mine"; echo "no mutex"; exit 3; }
cp "$TABLE" "$T/wave-1127/🗑️generated/H226/budget-table.saved"
file=$(python3 "$T/🧰️scripts/H155/make-typecheck-proof.py" "$T/🧰️scripts/H226/proof-tc" "$@") || { rm -r "$mutex" "$mine"; exit 1; }
print -r -- "$file" > "$out.files"
python3 "$T/🧰️scripts/H155/budget-window.py" add "$file"
sleep 25
"$T/🧰️scripts/H155/run-proof.sh" "$out" 3000 "$out.files"
python3 "$T/🧰️scripts/H155/budget-window.py" remove "$file"
cmp "$TABLE" "$T/wave-1127/🗑️generated/H226/budget-table.saved" && echo "table byte-identical" || echo "TABLE DIFFERS"
python3 -c "import json,sys;p=[r['path'] for r in json.load(open(sys.argv[1]))['files']];print('paths ascending:',p==sorted(p))" "$TABLE"
rm -r "$mutex" "$mine"
