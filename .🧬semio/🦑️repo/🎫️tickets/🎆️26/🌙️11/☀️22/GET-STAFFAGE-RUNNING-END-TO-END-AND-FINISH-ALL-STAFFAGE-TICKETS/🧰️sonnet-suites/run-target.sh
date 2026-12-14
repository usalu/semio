#!/bin/bash
# usage: run-target.sh <react|site> ; waits for run-long.done, then runs all feature folders of the target in chunks of 12
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS"
S="🎓️teaching/🏛️architecture/🧍️staffage"
case "$1" in react) D="$S/🎯️targets/⚛️react/🧪️tests";; site) D="$S/🌐️site/🧪️tests";; esac
cd /Users/ueli/Documents/semio || exit 1
G="$T/🗑️generated/sonnet-suites/batches"; mkdir -p "$G"
until [ -f "$T/🗑️generated/sonnet-suites/run-long.done" ]; do sleep 15; done
files=(); for d in "$D"/*/; do if [ -f "$d🥒️.feature" ]; then files+=("$d🥒️.feature"); elif [ -f "$d🟦️.ts" ] && [ "$(basename $d)" != "🎚️config" ]; then files+=("$d🟦️.ts"); elif [ -f "$d🟦️.tsx" ]; then files+=("$d🟦️.tsx"); fi; done
n=0
for ((i=0;i<${#files[@]};i+=12)); do
  n=$((n+1)); s=$(date +%s)
  repo test-file --json --level=quick --language=en "${files[@]:i:12}" > "$G/$1-$n.quick.json" 2> "$G/$1-$n.quick.err"
  echo "$1-$n quick exit $? secs $(( $(date +%s)-s )) at $(date +%H:%M)" >> "$G/index.txt"
done
echo done > "$T/🗑️generated/sonnet-suites/run-$1.done"
