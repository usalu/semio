#!/bin/zsh
cd "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/RC1" || exit 1
for ceiling in 200 300; do
echo "--- before ceiling $ceiling"; bun load.ts /Users/ueli/Documents/semio $ceiling 20
echo "--- after ceiling $ceiling"; bun load.ts /Users/ueli/semio-wave-sp/1206/RC1/proof/live $ceiling 20
done
