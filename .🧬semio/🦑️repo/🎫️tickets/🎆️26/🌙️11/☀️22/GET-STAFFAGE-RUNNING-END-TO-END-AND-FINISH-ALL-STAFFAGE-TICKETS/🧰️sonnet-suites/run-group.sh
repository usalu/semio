#!/bin/bash
# usage: run-group.sh <name> <folder>... ; one repo test-file call, json to generated/sonnet-suites-2/<name>.json
cd /Users/ueli/Documents/semio || exit 1
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS"
S="🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests"
G="$T/🗑️generated/sonnet-suites-2"; mkdir -p "$G"
name=$1; shift
files=(); for f in "$@"; do files+=("$S/$f/🥒️.feature"); done
repo test-file --json --level=${LEVEL:-quick} --language=en "${files[@]}" > "$G/$name.json" 2> "$G/$name.err"
echo "$name exit $?" >> "$G/index.txt"
