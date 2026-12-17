#!/bin/sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/FLEET-MACHINE-POWER-RESOURCE-AND-CACHE-TELEMETRY"
M="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/💽️storage/🟨️.mjs"
for t in run-logs entry-code rebuildable-caches build-views retained-births build-images worktree-cache build-outputs dependency-generations repository-caches; do
 bun "$M" plan /Users/ueli/Documents/semio $t > "$T/🗑️generated/plan-$t.json" 2>"$T/🗑️generated/plan-$t.err"
done
echo done > "$T/🗑️generated/plans.done"
