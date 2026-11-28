#!/bin/zsh
# usage: run.sh <list> <out.jsonl> <budget-seconds> <parallel>; prints nothing, writes one JSON row per file
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
cd /Users/ueli/Documents/semio && BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 nice -n 10 bun "$G/🧰️scripts/H159/offload.ts" "$2" "$3" "$4" < "$1"
