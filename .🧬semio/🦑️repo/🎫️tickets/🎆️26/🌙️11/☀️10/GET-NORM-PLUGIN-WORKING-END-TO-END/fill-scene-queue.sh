#!/bin/bash
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"
for f in ✏️s/🔌️plugins/📕️norm/🗿️artifacts/*/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/🧪️tests/🎬️scene-*-1/🥒️.feature; do
  case "$f" in *din4108*) continue;; esac
  case=$(basename "$(dirname "$f")")
  owner="${f%/🧪️tests/*}"
  name="fill-${case#🎬️scene-}"
  sh "$T/run-scene-case.sh" quick subject "$owner" "$case" "$name" >/dev/null 2>&1
  python3 "$T/fill-scene-counts.py" "norm/$name" "$f" >> "$T/🗑️generated/scene-b/fill.log" 2>&1
done
echo finished >> "$T/🗑️generated/scene-b/fill.log"
