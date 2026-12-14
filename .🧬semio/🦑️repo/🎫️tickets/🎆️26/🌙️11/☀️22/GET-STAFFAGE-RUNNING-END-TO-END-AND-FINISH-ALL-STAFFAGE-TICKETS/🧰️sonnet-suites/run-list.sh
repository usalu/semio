#!/bin/bash
# usage: run-list.sh <list-file>; lines "<level> <folder>"; one repo test-file at a time
cd /Users/ueli/Documents/semio || exit 1
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS"
S="🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests"
G="$T/🗑️generated/sonnet-suites/runs"
mkdir -p "$G"
while read -r level folder; do
  [ -z "$folder" ] && continue
  s=$(date +%s)
  repo test-file --json --level="$level" --language=en "$S/$folder/🥒️.feature" > "$G/$folder.$level.json" 2> "$G/$folder.$level.err"
  echo "$folder $level exit $? secs $(( $(date +%s)-s )) at $(date +%H:%M)" >> "$G/index.txt"
done < "$1"
echo done > "$G/$(basename $1).done"
