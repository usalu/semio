#!/bin/zsh
# 🧪️ The moment measurement of every animated asset of the catalog in one grant of 1200 MB: catalog.sh [<category>] → ../🗑️generated/sonnet-moment/catalog[-<category>].txt
L="${0:A:h}"
R=/Users/ueli/Documents/semio
S="🎓️teaching/🏛️architecture/🧍️staffage"
cd "$R" || exit 1
out="$L/../🗑️generated/sonnet-moment/catalog${1:+-$1}.txt"
repo capacity run --memory=1200 --language=en -- repo tools exec bun -- "$S/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts" --samples 5 ${1:+--category $1} 2>&1 | grep -v '^Run 2026\|^\[capacity\]\|^\[tools\]\|^Waiting\|^Queued' > "$out"
