#!/bin/sh
# 🏃️ Builds a draft of one manga sheet of worker manga-c and checks and previews it: sh c-run.sh <category>/<slug> [look.ts options, e.g. --scales 50 --pose <id>]
# Without CATALOG=1 the rendition is written to ../🗑️generated/manga/c/draft/<slug>.json; with CATALOG=1 it is written to the catalog.
HERE="$(cd "$(dirname "$0")" && pwd)"
ASSET="$1"; shift
SLUG="${ASSET#*/}"
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
DRAFT="$HERE/../🗑️generated/manga/c/draft"
if [ "$CATALOG" = "1" ]; then
  python3 "$HERE/author.py" "$ASSET" || exit 1
  cd "$HERE/../../../../../../../.." && repo capacity run --memory=1500 --cpu=1 -- "$BUN" "$HERE/look.ts" --asset "$ASSET" "$@" 2>&1 | grep -v "^\[capacity\]"
else
  python3 "$HERE/author.py" --draft "$DRAFT" "$ASSET" || exit 1
  cd "$HERE/../../../../../../../.." && repo capacity run --memory=1500 --cpu=1 -- "$BUN" "$HERE/look.ts" --asset "$ASSET" --rendition "$DRAFT/$SLUG.json" "$@" 2>&1 | grep -v "^\[capacity\]"
fi
