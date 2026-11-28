#!/bin/sh
R=/Users/ueli/Documents/semio; T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"; cd "$R" || exit 1
BUN=$(ls -d ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
for l in en de; do JOURNEY=surfaces "$BUN" "$T/journey-surfaces.ts" $l > "$T/🗑️generated/vl-surfaces-$l-final.log" 2>&1; cp "$T/🗑️generated/journey/surfaces.json" "$T/🗑️generated/vl-surfaces-$l-final.json"; done
echo "exit 0" > "$T/🗑️generated/vl-journeys-done.txt"
