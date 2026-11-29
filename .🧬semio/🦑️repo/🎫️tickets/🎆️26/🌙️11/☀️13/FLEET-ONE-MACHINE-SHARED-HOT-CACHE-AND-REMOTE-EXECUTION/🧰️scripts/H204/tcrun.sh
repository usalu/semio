#!/bin/zsh
# usage: tcrun.sh <stage-dir>: waits for the budget-table mutex, runs the typecheck window of the stage on idle workers, verifies the table is byte-identical, releases the mutex (the proof slot is taken by the caller)
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"; G="$T/wave-1127/🗑️generated/H204"
BT="🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🔣️.json"
got=0
for i in $(seq 1 40); do if mkdir "$P/budget-table" 2>/dev/null; then got=1; break; fi; sleep 60; done
[ $got = 1 ] || { echo nomutex > "$G/tc.status"; echo done > "$G/tc.done"; exit 1; }
printf 'H204\n%s\n' $(date +%s) > "$P/budget-table/owner"
cp "$BT" "$G/budget-table.saved"
zsh "$T/🧰️scripts/H204/typecheck-window.sh" "$G/tc.jsonl" "$1"
if cmp -s "$BT" "$G/budget-table.saved"; then echo identical > "$G/tc.budget-check"; else cp "$G/budget-table.saved" "$BT"; echo restored-from-copy > "$G/tc.budget-check"; fi
rm -r "$P/budget-table"
echo done > "$G/tc.done"
