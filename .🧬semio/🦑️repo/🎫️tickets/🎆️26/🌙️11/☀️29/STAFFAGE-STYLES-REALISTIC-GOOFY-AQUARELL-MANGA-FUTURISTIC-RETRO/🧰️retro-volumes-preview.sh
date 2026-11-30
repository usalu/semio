#!/bin/sh
# 📻 Previews retro styled volumes: `sh 🧰️retro-volumes-preview.sh <slug> [extra preview flags]`; console to 🗑️generated/retro-volumes/<slug>.txt.
HERE="$(cd "$(dirname "$0")" && pwd)"
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun 2>/dev/null | head -n 1)"
[ -x "$BUN" ] || BUN="$(ls "$HERE"/../../../../../../../.cache/b/t/m/bun/*/bun | head -n 1)"
SLUG="$1"; shift
mkdir -p "$HERE/🗑️generated/retro-volumes"
"$BUN" "$HERE/🧰️styled-model-preview.ts" --asset "$SLUG" --style retro "$@" 2>&1 | tee "$HERE/🗑️generated/retro-volumes/$SLUG.txt"
