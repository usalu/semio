#!/bin/sh
# 🎈 Rebuilds the goofy 3D bodies and previews them: sh ./🧰️goofy-volumes-shot.sh <asset-id|all> [preview arguments, e.g. --pose pointing]; pictures land in 🗑️generated/styled-3d/goofy.
cd "$(dirname "$0")" || exit 1
bun=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun 2>/dev/null | head -1); [ -n "$bun" ] || bun=$(ls ../../../../../../../.cache/b/t/m/bun/*/bun | head -1)
mkdir -p "🗑️generated/goofy"
[ -f "🗑️generated/goofy/frames.json" ] || "$bun" "./🧰️goofy-rings.ts" frames "🗑️generated/goofy/frames.json" || exit 1
asset="$1"; shift
[ "$asset" = "all" ] && set_assets="standing-adult domestic-cat apple-tree cafe-chair city-car street-lamp" || set_assets="$asset"
python3 "./🧰️goofy-volumes-author.py" $set_assets || exit 1
for a in $set_assets; do
  for try in 1 2 3 4 5; do
    "$bun" "./🧰️styled-model-preview.ts" --asset "$a" --style goofy "$@" > "🗑️generated/goofy/shot-$a.txt" 2>&1 && break
    sleep 3
  done
  grep -E "^==|validators|envelope|silhouette|^error" "🗑️generated/goofy/shot-$a.txt"
done
