#!/usr/bin/env bash
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END"
while IFS=$'\t' read -r k m; do
  n=$(python3 -c 'import sys;print({"🖨️raster":"raster","🀄️wfc":"wfc","💠️lowpoly":"lowpoly","📸️jpg":"jpg","📖️pdf":"pdf"}[sys.argv[1]])' "$k")
  echo "== $n start $(date +%H:%M)"
  "$T/run-suite.sh" "$k" "${m#/Users/ueli/Documents/semio/}" "$n" | cut -c1-250
  echo "== $n done $(date +%H:%M): $(grep -c 'test result: ok' "$T/🗑️generated/suite-$n.txt") ok, $(grep -c 'test result: FAILED' "$T/🗑️generated/suite-$n.txt") failed"
done < /private/tmp/claude-501/s/428942621170/scratchpad/manifests.txt
echo ALL-DONE; echo suites-done > "$T/🗑️generated/suites-done.txt"
