#!/bin/sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END"
G="$T/🗑️generated"; S="$G/hub-ext-summary.log"
while ! grep -q "r2-🔥️aec-building-energy" "$S"; do sleep 15; done
cd /Users/ueli/Documents/semio/🌎️hub && sh "$T/admit.sh" 4096 4 sh "$T/rust-native.sh" test --no-fail-fast -p semio-hub-cad -p semio-hub-cad-component -p semio-hub-stdio-cad > "$G/hub-ext-hub-cad3.log" 2>&1; echo "hub-cad3 exit $?" >> "$S"
