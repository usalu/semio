#!/bin/zsh
# usage (cwd = checkout): window.sh <jsonl> <heavy-proof-test-file>   declares the peak of a heavy proof test file (typecheck, overlay) in the test file budgets table for the duration of the run on idle workers, always removes it again
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
out=$1; file=$2
print -r -- "$file" > "$out.files"
python3 "$T/🧰️scripts/H155/budget-window.py" add "$file" || exit 1
trap 'python3 "$T/🧰️scripts/H155/budget-window.py" remove "$file"' EXIT
sleep 25
"$T/🧰️scripts/H155/run-proof.sh" "$out" 3000 "$out.files"
