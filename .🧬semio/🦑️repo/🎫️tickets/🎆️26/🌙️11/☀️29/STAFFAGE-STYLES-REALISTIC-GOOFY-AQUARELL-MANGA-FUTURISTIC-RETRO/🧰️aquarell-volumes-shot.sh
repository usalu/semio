#!/bin/sh
# 📸 Rebuilds the aquarell volumes of one asset from its sheet and renders the shared styled preview: sh 🧰️aquarell-volumes-shot.sh <slug> [preview arguments]
cd "$(dirname "$0")" || exit 1
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
slug=$1; shift
python3 "🧰️aquarell-volumes-$slug.py" && "$BUN" ./🧰️styled-model-preview.ts --asset "$slug" --style aquarell "$@" 2>&1 | grep -v "^written"
