#!/bin/sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
G="$T/🗑️generated"
log="$G/$1.log"
shift
cd /Users/ueli/Documents/semio || exit 1
repo capacity run --memory=5500 -- repo cargo --store=shared --configuration=prototype -- test "$@" > "$log" 2>&1
echo "exit $?" >> "$log"
grep -E '^test result|^error(\[|:)|^test .* FAILED|^failures:|Running |^exit |^\[disk\]' "$log" | cut -c1-260
