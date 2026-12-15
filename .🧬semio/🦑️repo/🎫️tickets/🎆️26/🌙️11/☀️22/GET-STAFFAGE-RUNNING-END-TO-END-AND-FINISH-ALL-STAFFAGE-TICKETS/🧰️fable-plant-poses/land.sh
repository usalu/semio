#!/bin/sh
# 🛬 Claims the catalog file of each plant (repo claim, lane fable-plant-poses; a refused claim skips the plant) and writes the proven candidate landing/<slug>.json over it (temp file, rename) when the catalog file still equals before/<slug>.json; the bytes landed are kept as landed/<slug>.json. With --again the kept landed/<slug>.json is written again over a catalog file that was set back to before/<slug>.json (a catalog file that is neither is left and named): land.sh [--again] <slug>...
D="$(cd "$(dirname "$0")" && pwd)"; C="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation"; mkdir -p "$D/landed"
again=""; [ "$1" = --again ] && { again=1; shift; }
for slug in "$@"; do
  A="$C/$slug/🔣️.json"; from="$D/landing/$slug.json"; [ -n "$again" ] && from="$D/landed/$slug.json"
  [ -f "$from" ] || { echo "$slug: no candidate at $from"; continue; }
  cmp -s "$A" "$from" && { [ -n "$again" ] || cp "$from" "$D/landed/$slug.json"; echo "$slug: already landed"; continue; }
  cmp -s "$A" "$D/before/$slug.json" || { echo "$slug: the catalog file is neither the file before nor the candidate, not written"; continue; }
  repo claim add "$A" --agent=fable-plant-poses --note="fable-plant-poses: flat shapes to body shapes so every pose passes the silhouette gate" --language=en > /dev/null 2>&1 || { echo "$slug: claim refused, not written"; continue; }
  cmp -s "$A" "$D/before/$slug.json" || { echo "$slug: the catalog file is neither the file before nor the candidate, not written"; continue; }
  cp "$from" "$A.fable-plant-poses.tmp" && mv "$A.fable-plant-poses.tmp" "$A" && { [ -n "$again" ] || cp "$from" "$D/landed/$slug.json"; echo "$slug landed${again:+ again}"; }
done
