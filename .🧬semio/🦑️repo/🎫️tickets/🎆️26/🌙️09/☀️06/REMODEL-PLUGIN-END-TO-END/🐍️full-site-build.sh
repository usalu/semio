#!/bin/sh
# 🏗️ One complete site build: component (takes the build lock, about 70 minutes), the site patches of ~/.rb/pg, the bundle and a staged copy of the site folder. Delivers nothing; publish with 🐍️site-publish.py after the journeys pass. Usage (repo root): sh <this file>
ticket="$(cd "$(dirname "$0")" && pwd)"
log="$ticket/🗑️generated/full-site-build.log"
exec > "$log" 2>&1
export LC_ALL=en_US.UTF-8
echo "started $(date '+%F %T')"
SEMIO_LANGUAGE=en /Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun "$ticket/📜️crate-preflight.ts" "$HOME/.rb/work/base" || { echo "RESULT crate preflight refused"; exit 5; }
SEMIO_LANGUAGE=en /Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun "$ticket/📜️crate-preflight.ts" "$HOME/.rb/rm" || { echo "RESULT crate preflight refused"; exit 5; }
sh "$ticket/🐍️browser-build-2.sh" || { echo "RESULT component failed $(date +%T)"; exit 1; }
for fix in site-build-pg operation-owner-fix still-preparation-fix; do
  python3 -I "$ticket/🐍️$fix.py" "$HOME/.rb/pg" || { echo "RESULT patch $fix failed"; exit 2; }
done
sh "$ticket/🐍️site-build.sh" > "$ticket/🗑️generated/site-build.log" 2>&1 || { tail -30 "$ticket/🗑️generated/site-build.log"; echo "RESULT bundle failed"; exit 3; }
worker="$ticket/🗑️generated/site/🔌️plugin-modules/🧵️shard/🟨️shard-worker.js"
bun=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
[ -f "$worker" ] && "$bun" "$ticket/📜️shard-worker-regen.ts" "$worker" && "$bun" build --no-bundle "$worker" > /dev/null && grep -q 'semio.boot-progress' "$worker" || { echo "RESULT shard worker failed"; exit 6; }
echo "shard worker written from the build copy"
candidate="$ticket/🗑️generated/candidate"
mkdir -p "$candidate/.git"
python3 -I "$ticket/🐍️site-publish.py" "$ticket/🗑️generated/site" "$candidate" || { echo "RESULT staging failed"; exit 4; }
echo "RESULT ok $(date '+%F %T')"
