#!/bin/bash
# usage: run-batch.sh <level> <batch-name> <folder>...; one repo test-file call over many features (pool), json per batch
cd /Users/ueli/Documents/semio || exit 1
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS"
S="🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests"
G="$T/🗑️generated/sonnet-suites/batches"
mkdir -p "$G"
level=$1; name=$2; shift 2
files=(); for f in "$@"; do files+=("$S/$f/🥒️.feature"); done
s=$(date +%s)
repo test-file --json --level="$level" --language=en "${files[@]}" > "$G/$name.$level.json" 2> "$G/$name.$level.err"
echo "$name $level exit $? secs $(( $(date +%s)-s )) at $(date +%H:%M)" >> "$G/index.txt"
