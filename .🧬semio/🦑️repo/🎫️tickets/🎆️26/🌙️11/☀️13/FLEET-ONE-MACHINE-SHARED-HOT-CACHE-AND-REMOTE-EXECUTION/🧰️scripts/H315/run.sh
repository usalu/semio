#!/bin/zsh
# usage (cwd = checkout): run.sh <out.jsonl> <files.txt> : takes a slot, runs the proof files through the test-file remote port (parallel 2), drops the slot
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION";S=$T/🧰️scripts/H315
$S/slot.sh take > /dev/null || exit 1
sleep 35
BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun $S/offload-proof.ts $1 900 2 < $2 > $1.out 2>&1
$S/slot.sh drop
