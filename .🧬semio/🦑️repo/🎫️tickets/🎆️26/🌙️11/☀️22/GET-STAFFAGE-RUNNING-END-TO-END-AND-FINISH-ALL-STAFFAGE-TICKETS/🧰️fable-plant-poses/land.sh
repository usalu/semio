#!/bin/sh
# 🛬 Writes the proven candidate landing/<slug>.json over the catalog file (temp file, rename) when the catalog file still equals before/<slug>.json or already is the candidate: land.sh <slug>...
D="$(cd "$(dirname "$0")" && pwd)"; C="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation"
for slug in "$@"; do
  A="$C/$slug/🔣️.json"
  cmp -s "$A" "$D/landing/$slug.json" && { echo "$slug: already landed"; continue; }
  cmp -s "$A" "$D/before/$slug.json" || { echo "$slug: the catalog file changed since the candidate was made, not written"; continue; }
  cp "$D/landing/$slug.json" "$A.fable-plant-poses.tmp" && mv "$A.fable-plant-poses.tmp" "$A" && echo "$slug landed"
done
