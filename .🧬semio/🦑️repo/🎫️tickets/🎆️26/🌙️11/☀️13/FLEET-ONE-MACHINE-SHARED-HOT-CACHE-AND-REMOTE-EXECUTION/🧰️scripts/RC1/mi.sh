#!/bin/zsh
cd "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/RC1" || exit 1
for variant in default purge0; do
 echo "--- live code, $variant"
 if [ $variant = purge0 ]; then export MIMALLOC_PURGE_DELAY=0; else unset MIMALLOC_PURGE_DELAY; fi
 RC1_SLOW=300 RC1_UP=60 bun load.ts /Users/ueli/Documents/semio 614 25
done
