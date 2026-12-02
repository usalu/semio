#!/bin/sh
# 🔍️ Worker manga-e: authors a draft of one sheet into ../🗑️generated/manga/e-draft, checks and previews it with `look.ts` and cuts the magnified contact sheet into tiles of 1400 px.
# Usage: sh e-look.sh <category>/<slug> <scales> [height] [look.ts flags …]   (CATALOG=1 reads the catalog rendition instead of authoring a draft)
set -e
HERE="$(cd "$(dirname "$0")" && pwd)"
T2="$(dirname "$HERE")"
ASSET="$1"; SCALES="$2"; HEIGHT="${3:-1000}"; shift; shift; [ $# -gt 0 ] && shift
SLUG="${ASSET#*/}"
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
if [ "$CATALOG" = "1" ]; then RENDITION=""; else python3 "$HERE/author.py" --draft "$T2/🗑️generated/manga/e-draft" "$ASSET" >/dev/null; RENDITION="--rendition $T2/🗑️generated/manga/e-draft/$SLUG.json"; fi
cd "$T2/../../../../../../.."
repo capacity run --memory=1500 --cpu=1 -- "$BUN" "$HERE/look.ts" --asset "$ASSET" $RENDITION --scales "$SCALES" --height "$HEIGHT" "$@" 2>&1 | cut -c1-420 | grep -v "^\[capacity\]\|^   /"
for PNG in "$T2/🗑️generated/manga/look/$SLUG-"*.png; do
  case "$PNG" in *-t[0-9].png) continue;; esac
  [ "$PNG" -nt "$HERE/author.py" ] || continue
  W=$(sips -g pixelWidth "$PNG" | tail -1 | awk '{print $2}')
  N=$(( (W + 1399) / 1400 ))
  I=0
  while [ $I -lt $N ]; do
    sips -c $((HEIGHT + 60)) 1400 --cropOffset 1 $((I * 1400 + 1)) "$PNG" --out "${PNG%.png}-t$I.png" >/dev/null 2>&1
    I=$((I + 1))
  done
  echo "$(basename "$PNG") $W px, $N tiles"
done
