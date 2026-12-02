#!/bin/sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END"
G="$T/🗑️generated"; S="$G/hub-ext-summary.log"

cd /Users/ueli/Documents/semio/🌎️hub && sh "$T/admit.sh" 4096 2 sh "$T/rust-native-j2.sh" test --no-fail-fast -p semio-hub-cad -p semio-hub-cad-component -p semio-hub-stdio-cad > "$G/hub-ext-hub-cad8.log" 2>&1; echo "hub-cad8 exit $?" >> "$S"
