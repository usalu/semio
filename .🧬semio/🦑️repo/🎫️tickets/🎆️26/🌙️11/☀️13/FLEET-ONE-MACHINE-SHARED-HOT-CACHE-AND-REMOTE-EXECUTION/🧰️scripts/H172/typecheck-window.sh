#!/bin/zsh
# usage (cwd = checkout): typecheck-window.sh <jsonl> <series-dir> <s1> [<s2>...]  builds the cumulative typecheck proof of the series (live + all stages), declares its peak for the duration of the run, runs it on idle workers, always removes the declaration
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
out=$1; shift
file=$(python3 "$T/🧰️scripts/H172/make-cum-typecheck.py" "$T/🧰️scripts/H172/proof" "$@") || exit 1
print -r -- "$file" > "$out.files"
cp "🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🔣️.json" "$out.budget-original"
python3 "$T/🧰️scripts/H172/budget-window.py" add "$file" || exit 1
trap 'python3 "$T/🧰️scripts/H172/budget-window.py" remove "$file"; cmp "$out.budget-original" "🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🔣️.json" && echo budget-restored-identical > "$out.budget-check" || echo BUDGET-DIFFERS > "$out.budget-check"' EXIT
sleep 45
"$T/🧰️scripts/H172/run-proof.sh" "$out" 3000 "$out.files"
