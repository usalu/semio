#!/bin/bash
cd "/Users/ueli/Documents/semio" || exit 1
n=0
while IFS= read -r rel; do
  n=$((n+1))
  f="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/${rel#./}"
  echo "$n\t$rel" >> "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/ui-routing-index.tsv"
  repo capacity run --memory=1536 --cpu=1 -- repo test-file "$f" > "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/ui-routing-$n.log" 2>&1
  echo "exit=$?" >> "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/ui-routing-$n.log"
done < "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/ui-files.txt"
echo DONE > "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/ui-routing-done.flag"
