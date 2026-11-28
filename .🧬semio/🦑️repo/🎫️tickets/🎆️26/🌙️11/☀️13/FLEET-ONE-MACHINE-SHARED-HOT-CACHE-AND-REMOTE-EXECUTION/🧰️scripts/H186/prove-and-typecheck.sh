#!/bin/zsh
# usage (cwd = checkout): prove-and-typecheck.sh <out-prefix> <stage-dir>   tests, then the typecheck window under the budget-table mutex
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
"$T/🧰️scripts/H186/prove.sh" "$1.jsonl" 3000 "$2"
"$T/🧰️scripts/H186/typecheck-guarded.sh" "$1-tc.jsonl" "$2"
