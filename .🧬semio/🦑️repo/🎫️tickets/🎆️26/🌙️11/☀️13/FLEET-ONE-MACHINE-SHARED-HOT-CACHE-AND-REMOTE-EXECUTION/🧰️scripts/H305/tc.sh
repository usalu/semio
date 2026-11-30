#!/bin/zsh
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"; SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
G="$T/wave-1127/🗑️generated/H305"
for n in 3 1 2 4 5 6; do mkdir "$P/slot-$n" 2>/dev/null && break; n=; done
[ -n "$n" ] || { echo noslot > "$G/tc.out"; exit 1; }
printf 'H305\n%s\n' $(date +%s) > "$P/slot-$n/owner"
for i in 1 2 3 4 5 6; do
BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H219/gate-typecheck.ts" $SP/H305/stage-capacity $SP/H305/stage-ownership $SP/H305/stage-reclaim > "$G/tc.out" 2>&1
grep -q '"kind": "unavailable"' "$G/tc.out" || break; sleep 40; done
rm -r "$P/slot-$n"; echo done > "$G/tc.done"
