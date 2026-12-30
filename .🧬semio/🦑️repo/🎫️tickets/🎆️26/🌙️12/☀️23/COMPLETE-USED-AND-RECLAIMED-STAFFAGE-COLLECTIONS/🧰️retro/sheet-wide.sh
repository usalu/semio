#!/bin/bash
# 🖼️ One uncut retro proof sheet of the rendition in the catalog (all cells, 2D and axonometric views, at double size): sheet-wide.sh <slug> <name> [proof flags]. PNG lands in 🗑️generated/retro/<slug>/<slug>-<name>.png.
K="$(cd "$(dirname "$0")/.." && pwd)"; R="$(cd "$K/../../../../../../.." && pwd)"
T2="$(ls -d "$K"/../../../*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES)"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); slug=$1; name=$2; shift 2; G="$K/🗑️generated/retro/$slug"; tag="k-$slug-$name"; cd "$R"; mkdir -p "$G"
python3 "$K/slot.py" "$BUN" "$T2/🧰️retro/proof.ts" --asset "$slug" --tag "$tag" --height 400 --cell-width 700 --width 4300 "$@" 2>&1 | grep -E '^==|envelope|silhouette|issue|volume-|style-' | cut -c1-700
sheet="$(find "$T2/🗑️generated/retro/$tag" -name '*.png' | head -1)"; if [ -n "$sheet" ]; then mv "$sheet" "$G/$slug-$name.png"; else echo "MISSING SHEET $name"; fi; rm -rf "$T2/🗑️generated/retro/$tag"
