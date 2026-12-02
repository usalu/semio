#!/bin/sh
# 🏃 Worker d: rebuilds one aquarell sheet, validates it with the real registry and looks at the given scales: sh d-run.sh <slug> "<scales>" [c-look arguments]
cd "$(dirname "$0")" || exit 1
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
slug=$1; scales=$2; shift 2
python3 "$slug.py" $scales || exit 1
repo capacity run --memory=3000 --cpu=1 -- "$BUN" ../🧰️check-styles-all.ts --style aquarell --asset "$slug" 2>&1 | grep -v "^\[capacity\|manifest" | tail -12
for scale in $scales; do
  repo capacity run --memory=1500 --cpu=1 -- "$BUN" c-look.ts --asset "$slug" --scale "$scale" "$@" 2>&1 | grep -v "^\[capacity" | cut -c1-600
done
