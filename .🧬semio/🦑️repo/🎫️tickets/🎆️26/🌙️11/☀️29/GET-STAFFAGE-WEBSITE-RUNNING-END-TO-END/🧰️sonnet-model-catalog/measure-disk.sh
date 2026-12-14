#!/bin/zsh
# usage: measure-disk.sh  type-checks the library once, then measures the disk of whole and consumed exports (results: disk.out)
D="${0:A:h}"
repo capacity run --memory=2000 --cpu=1 -- /bin/sh "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🧰️sonnet-tone-fill/tsc.sh" library > "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🗑️generated/sonnet-model-catalog/tsc-run.out" 2>&1
for a in "used-washbasin-vanity" "used-washbasin-vanity consumed" "barista consumed" "barista"; do "$D/run.sh" 1200 disk.ts ${=a} 2>&1 | grep '^{' >> "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🗑️generated/sonnet-model-catalog/disk.out"; done
echo done >> "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🗑️generated/sonnet-model-catalog/disk.out"
