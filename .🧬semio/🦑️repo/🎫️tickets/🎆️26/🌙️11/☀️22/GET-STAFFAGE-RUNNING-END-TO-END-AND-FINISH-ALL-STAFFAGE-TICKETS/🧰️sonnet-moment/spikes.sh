#!/bin/zsh
# 🔬️ Fine scan of one clip under one 1200 MB grant: spikes.sh <asset> <clip> <from> <to> <step> → ../🗑️generated/sonnet-moment/spikes-<asset>.txt
L="${0:A:h}"
cd /Users/ueli/Documents/semio || exit 1
repo capacity run --memory=1200 --language=en -- repo tools exec bun -- "$L/spikes.ts" --asset "$1" --clip "$2" --from "$3" --to "$4" --step "$5" 2>&1 | grep -v '^Run 2026\|^\[capacity\]\|^\[tools\]\|^Waiting\|^Queued' > "$L/../🗑️generated/sonnet-moment/spikes-$1.txt"
