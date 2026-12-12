#!/bin/sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
G="$T/🗑️generated"
cd /Users/ueli/Documents/semio || exit 1
for p in "$@"; do
  repo capacity run --memory=3500 -- repo cargo --store=shared --configuration=prototype -- test -p "$p" $DT_EXTRA > "$G/dtest-$p.log" 2>&1
  echo "exit $?" >> "$G/dtest-$p.log"
  echo "== $p"; grep -E '^test result|^test .* FAILED|^failures:|^exit |^error(\[|:)' "$G/dtest-$p.log" | cut -c1-240
done > "$G/dtest-summary.log" 2>&1
echo done >> "$G/dtest-summary.log"
