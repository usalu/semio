#!/bin/sh
# 🔍️ Rasterises the nose details of corner-football-house (HG-1) at 1:50, 1:100 and 1:200 in en and de and publishes the house, one process after the other under a single capacity grant: `repo capacity run --memory=2000 -- sh corner-crops.sh`.
R=$(cd "$(dirname "$0")/../../../../../../../.." && pwd)
T=$(cd "$(dirname "$0")/.." && pwd)
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
cd "$R" || exit 1
while read -r scales ids languages window; do
  # shellcheck disable=SC2086
  "$BUN" "$T/🧰️fable-corner-twin/crop.ts" corner-football-house "$scales" "$ids" "$languages" $window 2>&1 | sed 's|.*/||'
done <<W
100,200 elevation-south en,de 0.25 0.19 0.08 0.05
100,200 elevation-east,elevation-west en,de 0.24 0.19 0.52 0.06
100,200 section-a en,de 0.68 0.19 0.08 0.14
50,100,200 roof-plan en,de 0.63 0.30 0.14 0.10
W
cd "$T/../../../🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY" && "$BUN" publish.ts corner-football-house 2>&1
echo CROPSDONE
