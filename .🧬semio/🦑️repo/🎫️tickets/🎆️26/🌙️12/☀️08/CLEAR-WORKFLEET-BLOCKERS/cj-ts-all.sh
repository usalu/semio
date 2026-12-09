#!/bin/zsh
cd /Users/ueli/Documents/semio
out=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/cj/ts-all.log"; : > "$out"
while read -r f; do
 echo "=== $f" >> "$out"
 SEMIO_LANGUAGE=en repo test-file "$f" 2>&1 | grep -E "^(passed|FAILED)|^First failure|^ *[0-9]+ (pass|fail)$" | cut -c1-260 >> "$out"
done < ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/cj/ts-files.txt"
echo ALLDONE >> "$out"
