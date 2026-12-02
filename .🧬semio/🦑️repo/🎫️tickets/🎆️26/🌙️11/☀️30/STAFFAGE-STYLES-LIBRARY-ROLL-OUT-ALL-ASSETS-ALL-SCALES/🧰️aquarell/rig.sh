#!/bin/sh
# 🦴 Rig check of one aquarell asset at the given scales in a pose or clip: sh rig.sh <slug> "<scales>" <look3d arguments>
cd "$(dirname "$0")" || exit 1
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
slug=$1; scales=$2; shift 2
for scale in $scales; do
  repo capacity run --memory=1500 --cpu=1 -- "$BUN" look3d.ts --asset "$slug" --scale "$scale" "$@" 2>&1 | grep -E "^==|validators|envelope pose|rror" | sed -E 's/\(real [^)]*\)//g; s/^/'"$scale"' /' | tr '\n' ' '
  echo
done
