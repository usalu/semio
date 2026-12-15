#!/bin/bash
# usage: run-serial.sh <name> <level> <folder>... ; one repo test-file call per folder (json per folder), serial
cd /Users/ueli/Documents/semio || exit 1
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS"
S="🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests"
G="$T/🗑️generated/sonnet-suites-2/serial2"; mkdir -p "$G"
name=$1; level=$2; shift 2
for f in "$@"; do
  repo test-file --json --level="$level" --language=en "$S/$f/🥒️.feature" > "$G/$f.json" 2> "$G/$f.err"
  echo "$f exit $?" >> "$G/$name.index"
done
