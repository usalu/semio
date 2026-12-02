#!/bin/sh
# 🏃 Rebuilds one aquarell sheet of worker e and prints the checks of the given scales through c-look: sh e-run.sh <slug> "<scales>" [c-look arguments]
cd "$(dirname "$0")" || exit 1
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
slug=$1; scales=$2; shift 2
python3 "$slug.py" $scales || exit 1
for scale in $scales; do
  repo capacity run --memory=1500 --cpu=1 -- "$BUN" c-look.ts --asset "$slug" --scale "$scale" "$@" 2>&1 | grep -v "^\[capacity" | sed -E 's/ real \[[^]]*\]//; s/real min.*//; s/^\/.*generated\/aquarell\//  png /'
done
