#!/bin/zsh
# usage: run-census.sh <list> <out.jsonl> <budget-seconds> <parallel>
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
cd /Users/ueli/Documents/semio && BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 nice -n 10 bun "$G/🧰️scripts/H128/offload-census.ts" "$2" "$3" "$4" < "$1"
