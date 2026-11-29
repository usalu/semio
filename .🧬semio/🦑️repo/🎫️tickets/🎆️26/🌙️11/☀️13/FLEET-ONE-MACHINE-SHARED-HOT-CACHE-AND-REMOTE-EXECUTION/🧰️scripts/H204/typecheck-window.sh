#!/bin/zsh
# usage (cwd = checkout): typecheck-window.sh <jsonl> <stage-dir>...  builds the typecheck proof of the stages (+ the proof overlay), declares its peak for the duration of the run, runs it on idle workers, always removes the declaration
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
out=$1; shift
file=$(python3 "$T/🧰️scripts/H204/make-typecheck-proof.py" "$T/🧰️scripts/H204/proof" "$@") || exit 1
print -r -- "$file" > "$out.files"
python3 "$T/🧰️scripts/H204/budget-window.py" add "$file" || exit 1
trap 'python3 "$T/🧰️scripts/H204/budget-window.py" remove "$file"' EXIT
sleep 25
"$T/🧰️scripts/H204/run-proof.sh" "$out" 3000 "$out.files"
