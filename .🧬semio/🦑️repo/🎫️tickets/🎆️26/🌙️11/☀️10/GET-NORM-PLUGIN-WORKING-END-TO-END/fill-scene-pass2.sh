#!/bin/bash
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"
L="$T/🗑️generated/scene-b/fill.log"
until grep -q '^finished' "$L"; do sleep 30; done
for pass in 1 2 3; do
  todo=0
  for f in ✏️s/🔌️plugins/📕️norm/🗿️artifacts/*/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/🧪️tests/🎬️scene-*-1/🥒️.feature; do
    grep -q '| 0 | 0 |' "$f" || continue
    todo=1
    case=$(basename "$(dirname "$f")"); owner="${f%/🧪️tests/*}"; name="p$pass-${case#🎬️scene-}"
    sh "$T/run-scene-case.sh" quick subject "$owner" "$case" "$name" >/dev/null 2>&1
    echo "pass $pass $case: $(python3 "$T/fill-scene-counts.py" "norm/$name" "$f" 2>&1 | tail -1 | cut -c1-200)" >> "$L"
  done
  [ $todo = 0 ] && break
done
echo "pass2finished" >> "$L"
