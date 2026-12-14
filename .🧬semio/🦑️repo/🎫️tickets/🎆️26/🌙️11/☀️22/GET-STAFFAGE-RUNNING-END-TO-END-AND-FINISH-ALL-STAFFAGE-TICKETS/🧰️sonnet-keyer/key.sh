#!/bin/zsh
# 🎹️ Key one asset with the sway keyer under one capacity grant: key.sh <asset id> [<keyer args…>] → ../🗑️generated/sonnet-keyer/<id>.txt (no write unless --write is given)
L="${0:A:h}"
R=/Users/ueli/Documents/semio
S="🎓️teaching/🏛️architecture/🧍️staffage"
cd "$R" || exit 1
id="$1"; shift
mkdir -p "$L/../🗑️generated/sonnet-keyer"
repo capacity run --memory=1200 --language=en -- repo tools exec bun -- "$S/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🎹️keyer/🟦️.ts" --asset "$id" "$@" 2>&1 | grep -v '^Run 2026\|^\[capacity\]\|^\[tools\]\|^Waiting\|^Queued' > "$L/../🗑️generated/sonnet-keyer/$id.txt"
