#!/bin/zsh
# usage: h.sh <asset> <clip> [steps] [pins]
R=/Users/ueli/Documents/semio; cd $R
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS"
f=$(ls 🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/*/$1/🔣️.json)
repo capacity run --memory=${MEMORY:-800} --language=en -- repo tools exec bun -- "$R/$T/🧰️sonnet-balance-audit/holds.ts" "$R/$f" $2 --steps ${3:-30} ${4:+--pins $4} 2>&1 | grep -v '^Run 2026\|^\[capacity\]\|^\[tools\]\|^Waiting\|^Queued' > "$R/$T/🗑️generated/sonnet-balance-audit/$1.$2.txt"
cat "$R/$T/🗑️generated/sonnet-balance-audit/$1.$2.txt"
