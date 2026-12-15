#!/bin/sh
cd /Users/ueli/Documents/semio || exit 1
B=$(ls .cache/b/t/m/bun/*/bun | head -1)
for f in "$@"; do "$B" test "./$f" 2>&1 | tail -${TAILN:-12}; done
