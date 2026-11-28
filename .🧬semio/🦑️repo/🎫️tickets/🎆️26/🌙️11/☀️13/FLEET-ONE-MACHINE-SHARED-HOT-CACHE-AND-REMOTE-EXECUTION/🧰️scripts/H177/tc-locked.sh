#!/bin/zsh
# usage (cwd = checkout): tc-locked.sh <jsonl> <stage-dir>...   typecheck window under the budget-table mutex, table verified byte-identical and valid afterwards
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; W="$T/wave-1127"
P="🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🔣️.json"
out=$1; shift
until mkdir "$W/proof-slots/budget-table" 2>/dev/null; do sleep 60; done
printf 'H177\n%s\n' "$(date +%s)" > "$W/proof-slots/budget-table/owner"
cp "$P" "$out.table"
trap 'rm -r "$W/proof-slots/budget-table"' EXIT
"$T/🧰️scripts/H177/typecheck-window.sh" "$out" "$@"
cmp "$P" "$out.table" && echo "table identical" >> "$out.done" || echo "TABLE DIFFERS" >> "$out.done"
