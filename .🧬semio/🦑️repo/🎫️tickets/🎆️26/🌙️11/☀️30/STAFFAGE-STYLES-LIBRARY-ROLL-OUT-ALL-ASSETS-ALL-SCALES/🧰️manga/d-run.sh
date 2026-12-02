#!/bin/sh
# 🏃️ Worker manga-d: builds a draft of one sheet (or, with CATALOG=1, the catalog rendition), checks and previews it with `look.ts`: sh d-run.sh <category>/<slug> [look.ts options, e.g. --scales 50,100 --pose <id> --height 900]
HERE="$(cd "$(dirname "$0")" && pwd)"
ASSET="$1"; shift
SLUG="${ASSET#*/}"
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
DRAFT="$HERE/../🗑️generated/manga/d-draft"
if [ "$CATALOG" = "1" ]; then
  python3 "$HERE/author.py" "$ASSET" || exit 1
  cd "$HERE/../../../../../../../.." && repo capacity run --memory=1500 --cpu=1 -- "$BUN" "$HERE/look.ts" --asset "$ASSET" "$@" 2>&1 | grep -v "^\[capacity\]" | cut -c1-1500
else
  python3 "$HERE/author.py" --draft "$DRAFT" "$ASSET" || exit 1
  cd "$HERE/../../../../../../../.." && repo capacity run --memory=1500 --cpu=1 -- "$BUN" "$HERE/look.ts" --asset "$ASSET" --rendition "$DRAFT/$SLUG.json" "$@" 2>&1 | grep -v "^\[capacity\]" | cut -c1-1500
fi
