#!/bin/sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END"
G="$T/🗑️generated"; S="$G/hub-ext-summary.log"
export CAD_CAP_MB=7800 CAD_OVER_PCT=200
cd /Users/ueli/Documents/semio/🌎️hub || exit 1
for p in semio-hub-cad semio-hub-cad-component semio-hub-stdio-cad; do
  sh "$T/admit.sh" 4000 2 sh "$T/rust-native-j2.sh" test --no-fail-fast -p $p > "$G/hub-ext-t9-$p.log" 2>&1; echo "t9-$p exit $?" >> "$S"
done
echo "T9 DONE" >> "$S"
