#!/bin/bash
# usage: measure-exports.sh <asset>... ; non-consumed export of each asset to a scratch directory, prints peak and end megabytes
cd /Users/ueli/Documents/semio || exit 1
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS"
for a in "$@"; do
  out="/private/tmp/claude-501/s/245221154057/scratchpad/exp-$a"; rm -rf "$out"; mkdir -p "$out"
  echo "ASSET $a" >> "$T/🗑️generated/sonnet-suites-2/measured.txt"
  OUT="$out" ASSET="$a" repo capacity run --memory=1500 --language=en -- repo tools exec bun -- "$T/🧰️sonnet-suites-2/export-size.ts" 2>&1 | grep -a "^EXPORT seconds" >> "$T/🗑️generated/sonnet-suites-2/measured.txt"
  rm -rf "$out"
done
echo done >> "$T/🗑️generated/sonnet-suites-2/measured.txt"
