#!/bin/zsh
# usage: [TAG=before] many.sh <tool.ts:asset>…  one capacity grant (the caller's), the pairs one after another, the output of each in the generated folder
D="${0:A:h}"
G="${D:h}/🗑️generated/sonnet-model-catalog"
B=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
cd /Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/📦️packages/🟦️typescript || exit 1
for pair in "$@"; do
  tool="${pair%%:*}"; id="${pair#*:}"
  s=$(date +%s)
  "$B" "$D/$tool" "$id" "${@:0:0}" > "$G/${tool:r}-$id.${TAG:-before}.txt" 2>&1
  echo "$tool $id exit $? secs $(( $(date +%s)-s ))" >> "$G/many.${TAG:-before}.index"
done
