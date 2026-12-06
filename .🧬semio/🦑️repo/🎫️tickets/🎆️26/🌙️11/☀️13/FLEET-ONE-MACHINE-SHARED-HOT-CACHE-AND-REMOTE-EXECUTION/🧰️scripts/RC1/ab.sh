#!/bin/zsh
cd "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/RC1" || exit 1
for round in 1 2; do
echo "--- before (live code) round $round"; bun load.ts /Users/ueli/Documents/semio 64 20
echo "--- after (stage overlay) round $round"; bun load.ts /Users/ueli/semio-wave-sp/1206/RC1/proof/live 64 20
done
