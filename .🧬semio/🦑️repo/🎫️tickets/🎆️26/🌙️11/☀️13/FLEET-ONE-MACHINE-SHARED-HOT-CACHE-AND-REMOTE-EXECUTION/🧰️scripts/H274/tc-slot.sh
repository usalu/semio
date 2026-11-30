#!/bin/zsh
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; P="$T/wave-1127/proof-slots"
for i in $(seq 1 7); do
  for n in 1 2 3 4 5 6; do
    if mkdir "$P/slot-$n" 2>/dev/null; then
      printf 'H274\n%s\n' $(date +%s) > "$P/slot-$n/owner"
      BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H274/real-typecheck.ts" "/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H274/mirror-live" "/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H274/combined"
      rm -r "$P/slot-$n"; echo released $n; exit 0
    fi
  done
  sleep 60
done
exit 3
