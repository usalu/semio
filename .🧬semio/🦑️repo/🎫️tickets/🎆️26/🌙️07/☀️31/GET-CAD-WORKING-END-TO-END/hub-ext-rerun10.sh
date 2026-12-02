#!/bin/sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END"
G="$T/🗑️generated"; S="$G/hub-ext-summary.log"
export CAD_CAP_MB=7800 CAD_OVER_PCT=200
cd /Users/ueli/Documents/semio/🌎️hub || exit 1
sh "$T/admit.sh" 4000 2 sh "$T/rust-native-j2.sh" test --no-fail-fast -p semio-hub-stdio-cad > "$G/hub-ext-t10-stdio.log" 2>&1; echo "t10-stdio exit $?" >> "$S"
