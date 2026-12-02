#!/bin/sh
# 🔍️ Worker manga-b: authors a draft of one sheet, checks and previews it with `look.ts` and cuts the magnified contact sheet into readable tiles.
# Usage: sh b-look.sh <category>/<slug> <scales> [height] [look.ts flags …]   (tiles: ../🗑️generated/manga/look/<slug>-<scale>-t<n>.png)
set -e
HERE="$(cd "$(dirname "$0")" && pwd)"
T2="$(dirname "$HERE")"
ASSET="$1"; SCALES="$2"; HEIGHT="${3:-1000}"; shift; shift; [ $# -gt 0 ] && shift
SLUG="${ASSET#*/}"
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
python3 "$HERE/author.py" --draft "$T2/🗑️generated/manga/b-draft" "$ASSET"
cd "$T2/../../../../../../.."
repo capacity run --memory=1500 --cpu=1 -- "$BUN" "$HERE/look.ts" --asset "$ASSET" --rendition "$T2/🗑️generated/manga/b-draft/$SLUG.json" --scales "$SCALES" --height "$HEIGHT" "$@" 2>&1 | cut -c1-1200 | grep -v "^\[capacity\]"
for SCALE in $(echo "$SCALES" | tr ',' ' '); do
  for PNG in "$T2/🗑️generated/manga/look/$SLUG-$SCALE"*.png; do
    case "$PNG" in *-t[0-9].png) continue;; esac
    W=$(sips -g pixelWidth "$PNG" | tail -1 | awk '{print $2}')
    N=$(( (W + 1399) / 1400 ))
    I=0
    while [ $I -lt $N ]; do
      sips -c $((HEIGHT + 60)) 1400 --cropOffset 1 $((I * 1400 + 1)) "$PNG" --out "${PNG%.png}-t$I.png" >/dev/null 2>&1
      I=$((I + 1))
    done
  done
done
