#!/bin/zsh
# usage (cwd = checkout): typecheck-window.sh <jsonl> <stage-dir>...  typecheck proof of the stages (copy of H155's, own proof folder), declares its peak for the run, always removes the declaration
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
out=$1; shift
file=$(python3 "$T/🧰️scripts/H155/make-typecheck-proof.py" "$T/🧰️scripts/H177/proof-tc" "$@") || exit 1
print -r -- "$file" > "$out.files"
python3 "$T/🧰️scripts/H155/budget-window.py" add "$file" || exit 1
trap 'python3 "$T/🧰️scripts/H155/budget-window.py" remove "$file"' EXIT
sleep 25
"$T/🧰️scripts/H155/run-proof.sh" "$out" 3000 "$out.files"
