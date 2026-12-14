#!/bin/sh
here=$(cd "$(dirname "$0")" && pwd)
R="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🗑️generated"
for c in D/backup D/before C/backup; do l=$(echo $c | tr / -); repo capacity run --memory=1500 --cpu=1 -- "$here/walker.sh" "$R/$c/walking-commuter.json" $l 2>&1 | grep '^{\|rror'; done
