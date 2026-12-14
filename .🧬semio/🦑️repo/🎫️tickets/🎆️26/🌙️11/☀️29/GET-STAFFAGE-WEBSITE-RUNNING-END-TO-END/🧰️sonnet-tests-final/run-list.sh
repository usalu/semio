#!/bin/bash
# usage: run-list.sh <list-file> ; each line "<level> <folder>"; one repo test-file at a time, json + log per folder
cd /Users/ueli/Documents/semio || exit 1
S="🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests"
G="$(cat /private/tmp/claude-501/s/786212554143/scratchpad/G.txt)/runs"
mkdir -p "$G"
while read -r level folder; do
  [ -z "$folder" ] && continue
  s=$(date +%s)
  repo test-file --json --level="$level" "$S/$folder/🥒️.feature" > "$G/$folder.$level.json" 2> "$G/$folder.$level.err"
  echo "$folder $level exit $? secs $(( $(date +%s)-s )) snapshot $(grep -o 'Source snapshot sha256:[0-9a-f]*' "$G/$folder.$level.err" | head -1) at $(date +%H:%M)" >> "$G/index.txt"
done < "$1"
echo done > "$G/$(basename $1).done"
