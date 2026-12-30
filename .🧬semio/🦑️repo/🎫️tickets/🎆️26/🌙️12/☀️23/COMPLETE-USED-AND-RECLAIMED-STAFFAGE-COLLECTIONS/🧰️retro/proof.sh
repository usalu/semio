#!/bin/bash
# 🗞️ Writes one retro script to the catalog and renders its 2D proof (all scales unless flags say otherwise): proof.sh <slug> [proof flags]. PNG lands in 🗑️generated/retro/<slug>/proof/.
K="$(cd "$(dirname "$0")/.." && pwd)"; R="$(cd "$K/../../../../../../.." && pwd)"
T2="$(ls -d "$K"/../../../*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES)"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); slug=$1; shift
cd "$R"; python3 "$K/🧰️retro/$slug.py" || exit 1
python3 "$K/slot.py" "$BUN" "$T2/🧰️retro/proof.ts" --asset "$slug" --tag "k-$slug" "$@" 2>&1 | grep -v '^$' | cut -c1-600
mkdir -p "$K/🗑️generated/retro/$slug/proof"; mv "$T2/🗑️generated/retro/k-$slug"/*.png "$K/🗑️generated/retro/$slug/proof/" 2>/dev/null; rm -rf "$T2/🗑️generated/retro/k-$slug"; ls "$K/🗑️generated/retro/$slug/proof/"
