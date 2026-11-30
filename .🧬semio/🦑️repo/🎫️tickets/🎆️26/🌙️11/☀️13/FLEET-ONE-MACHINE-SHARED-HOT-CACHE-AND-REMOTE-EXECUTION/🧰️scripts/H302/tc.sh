#!/bin/zsh
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"; SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
mkdir "$P/slot-1" && printf 'H302\n%s\n' $(date +%s) > "$P/slot-1/owner" || exit 1
for i in 1 2 3 4 5 6; do
BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H219/gate-typecheck.ts" $SP/H219/stage-capacity $SP/H219/stage-ownership $SP/H299/stage-reclaim > "$T/wave-1127/🗑️generated/H302/tc.out" 2>&1
grep -q '"kind": "unavailable"' "$T/wave-1127/🗑️generated/H302/tc.out" || break; sleep 40; done
rm -r "$P/slot-1"; echo done > "$T/wave-1127/🗑️generated/H302/tc.done"
