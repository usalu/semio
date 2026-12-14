#!/bin/zsh
# usage: TAG=before verdicts.sh <asset[:broken]>…  one capacity grant (the caller's): the verdict of each asset (canonical json) and its summary line in the generated folder
D="${0:A:h}"
G="${D:h}/🗑️generated/sonnet-model-catalog"
B=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
cd /Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/📦️packages/🟦️typescript || exit 1
for item in "$@"; do
  id="${item%%:*}"; mode="${item#*:}"; [[ "$mode" == "$item" ]] && mode=""
  name="$id${mode:+-$mode}"
  s=$(date +%s)
  "$B" "$D/verdict.ts" "$id" "$G/verdict-$name.${TAG:-before}.json" $mode 2> "$G/verdict-$name.${TAG:-before}.err" | tee -a "$G/verdicts.${TAG:-before}.summary" > /dev/null
  echo "$name exit $? secs $(( $(date +%s)-s ))" >> "$G/verdicts.${TAG:-before}.index"
done
