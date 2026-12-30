#!/bin/bash
# 🧮️ Runs every slider case on the candidate and the published site, alternating: fallback-matrix.sh <candidate> <published> <runs>
cd "$(dirname "$0")" || exit 1
for kind in one rapid early; do for editor in 2d 3d; do
  ./fallback-cases.sh "$1" $editor $kind "$3" 🗑️generated/graft/matrix-new-$editor-$kind.jsonl
  ./fallback-cases.sh "$2" $editor $kind "$3" 🗑️generated/graft/matrix-pub-$editor-$kind.jsonl
done; done
