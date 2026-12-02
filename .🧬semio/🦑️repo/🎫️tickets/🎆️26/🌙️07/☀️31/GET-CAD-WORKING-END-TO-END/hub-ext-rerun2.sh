#!/bin/sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END"
E="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🧩️extensions"
G="$T/🗑️generated"; S="$G/hub-ext-summary.log"
for d in 🏢️aec-building 📐️spatial-shape 🏛️aec-building-structure 🔥️aec-building-energy; do
  cd "$E/$d" && sh "$T/admit.sh" 4096 4 sh "$T/rust-native.sh" test --workspace --no-fail-fast > "$G/hub-ext-r2-$d.log" 2>&1; echo "r2-$d exit $?" >> "$S"
done
