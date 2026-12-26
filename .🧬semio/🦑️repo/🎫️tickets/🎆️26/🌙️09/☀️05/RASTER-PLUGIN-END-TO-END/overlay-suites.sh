#!/usr/bin/env bash
# The three Paint2dHost overlay suites on l2n, with the live node_modules linked for the run.
LIVE=/Users/ueli/Documents/semio; L3=/private/tmp/l2n; links=()
D=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); eval "$(sed -n '/^unlink_modules()/,/^}$/p' "$D/l3-test-slot.sh")"
R="$L3/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react"
trap unlink_modules EXIT; link_modules; cd "$R" || exit 2
/Users/ueli/.local/bin/repo capacity run --memory=1536 --cpu=1 -- /Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun "$L3/node_modules/.bin/vitest" run --config "./🧪️tests/🎚️config/geometry-order.config.ts" --maxWorkers=1 > "$D/🗑️generated/overlay-suites.txt" 2>&1
echo "rc=$?"; grep -v "capacity\]\|Waiting for" "$D/🗑️generated/overlay-suites.txt" | grep -E "✓|✗|×|❯|Test Files|Tests  |Error|FAIL|passed|failed" | head -40 | cut -c1-240
