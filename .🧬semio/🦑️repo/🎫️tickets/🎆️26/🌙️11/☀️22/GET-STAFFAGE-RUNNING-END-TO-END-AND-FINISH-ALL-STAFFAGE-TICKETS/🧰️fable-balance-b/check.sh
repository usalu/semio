#!/bin/zsh
# 🩺️ Runs the check CLI of the catalog, untouched, on a staged catalog root for each named asset, one capacity grant per asset: check.sh <root> <asset id>…
root="$1"; shift
for a in "$@"; do
  cd /Users/ueli/Documents/semio && repo capacity run --memory=1500 --language=en -- repo tools exec bun -- "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --catalog "$root" --asset "$a" 2>&1 | grep -v '^\[capacity\]\|^Run \|^Queued\|^Waiting\|^\[tools\]'
  echo "exit ${pipestatus[1]} $a"
done
