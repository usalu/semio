#!/bin/sh
# Runs every building-area event script through the oracle simulator and prints one result line per script.
cd "$(dirname "$0")/.." || exit 1
assets="$(git rev-parse --show-toplevel)/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions"
mkdir -p 🗑️generated/building-area
for script in interaction-scripts/building-area-*.json; do
  name="${script#interaction-scripts/building-area-}"; name="${name%.json}"
  case "$name" in
    slab-*) tool=placeSlab ;; ceiling-*) tool=placeCeiling ;; roof-*) tool=placeRoof ;; stair-*) tool=placeStair ;;
    foundation-*) tool=placeFoundation ;; column-*) tool=placeColumn ;; mushroom-*) tool=placeMushroomColumn ;; concrete-wall-*) tool=placeConcreteWall ;;
  esac
  out="🗑️generated/building-area/$name.txt"
  python3 -I simulate-interaction.py "$assets"/*aec.building*/*interactions/*"$tool".json --script "$script" > "$out" 2>&1
  code=$?
  printf '%s exit=%s ignored=%s %s | %s\n' "$name" "$code" "$(grep -c '(ignored' "$out")" "$(grep '^final state' "$out")" "$(grep -c 'equals the committed parts: yes' "$out")"
done
