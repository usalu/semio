#!/bin/sh
# 🔭️ Writes the futuristic volumes of one asset and previews them: sh ./🧰️futuristic-volumes-preview.sh <asset> [preview flags…]
# The shared preview tool is run from a generated copy that keeps the pens of the asset: with the thinner futuristic pens the print profile refuses the realistic 1:50 drawing of the café chair and the cat, which the tool evaluates underneath.
cd "$(dirname "$0")" || exit 1
BUN=$(ls /Users/ueli/Documents/semio/.cache/b/t/m/bun/*/bun 2>/dev/null | head -1)
[ -x "$BUN" ] || BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
asset=$1; shift
mkdir -p 🗑️generated
sed -e 's|^const HERE = dirname(fileURLToPath(import.meta.url));|const HERE = dirname(dirname(fileURLToPath(import.meta.url)));|' -e '/^if (style.pens?.\["50"\] !== undefined) clone.representations/d' 🧰️styled-model-preview.ts > 🗑️generated/futuristic-volumes-styled-preview.ts
"$BUN" ./🧰️futuristic-volumes-atelier.ts "$asset" || exit 1
for try in 1 2 3 4; do
  "$BUN" ./🗑️generated/futuristic-volumes-styled-preview.ts --asset "$asset" --style futuristic "$@" > 🗑️generated/futuristic-volumes-preview.log 2>&1 && break
  grep -q "rasterising" 🗑️generated/futuristic-volumes-preview.log || break
  sleep 2
done
grep -v "^ *at " 🗑️generated/futuristic-volumes-preview.log
