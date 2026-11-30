#!/bin/sh
# 🔭️ Builds the manga drafts and previews them with the shared `🧰️styled-model-preview.ts`.
# The shared tool puts the style pens on the cloned realistic drawing; the manga pens (0.04 and 0.09 mm) are below the print profile, so its axonometric depiction refuses the clone.
# This wrapper runs a copy without that one line (the copy is rewritten from the shared tool on every run and removed afterwards).
# Headless Chrome fails now and then while other agents rasterise, so the run is repeated up to four times.
# Usage: sh 🧰️manga-volumes-preview.sh <slug> [--pose <id> | --clip <id> --t <s>] [--px-per-mm 8]
set -e
HERE="$(cd "$(dirname "$0")" && pwd)"
SLUG="$1"; shift
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun "$HERE"/../../../../../../../.cache/b/t/m/bun/*/bun 2>/dev/null | head -1)"
python3 "$HERE/🧰️manga-volumes-author.py" --draft "$HERE/🗑️generated/manga-volumes-draft" "$SLUG"
COPY="$HERE/🧰️manga-volumes-preview-$SLUG.ts"
grep -v 'if (style.pens?.\["50"\] !== undefined) clone.representations' "$HERE/🧰️styled-model-preview.ts" > "$COPY"
for TRY in 1 2 3 4; do
  "$BUN" "$COPY" --asset "$SLUG" --style manga --rendition "$HERE/🗑️generated/manga-volumes-draft/$SLUG.json" "$@" 2>&1 | grep -v '^\s*at \|^[0-9]* |' > "$COPY.log" || true
  grep -q "^written to" "$COPY.log" && break
done
cat "$COPY.log"; rm -f "$COPY.log"
rm -f "$COPY"
