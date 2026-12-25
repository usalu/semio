#!/bin/sh
# 🧪️ TypeScript tests of the node graph marks. Run from the repository root as `sh <ticket>/one-cargo.sh sh <ticket>/marks/verify-ts.sh`.
export SEMIO_LANGUAGE=en
out="${0%/marks/verify-ts.sh}/🗑️generated"
mkdir -p "$out"
N="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph"
i=0
for file in "$N/🏷️marks/🧪️tests/🟦️.test.ts" "$N/✍️edit-rows/🧪️tests/🟦️.test.ts" "$N/🪢️wire-drop/🧪️tests/🟦️.test.ts" "$N/♿️outline/🧪️tests/🟦️.test.tsx"; do
  i=$((i + 1))
  repo test-file "$file" > "$out/marks-ts-renderer-$i.txt" 2>&1
  echo "$file EXIT $?"
done
