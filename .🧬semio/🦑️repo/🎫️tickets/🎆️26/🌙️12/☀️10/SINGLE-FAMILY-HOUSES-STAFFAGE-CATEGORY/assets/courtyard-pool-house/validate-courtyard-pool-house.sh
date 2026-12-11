#!/bin/sh
# 🩺 Rebuilds the document with the author script and runs the validator on it: `validate-courtyard-pool-house.sh [probe] [validator flags]`.
cd "$(dirname "$0")" || exit 1
HERE=$(pwd)
python3 author-courtyard-pool-house.py || exit 1
FILE="$HERE/🔣️.json"
if [ "$1" = "probe" ]; then FILE="$HERE/🗑️generated/courtyard-pool-house-probe/🔣️.json"; shift; fi
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
cd "$HERE/../../../../../🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE" || exit 1
$BUN r3-validate.ts --file "$FILE" "$@" 2>&1 | cut -c1-600
