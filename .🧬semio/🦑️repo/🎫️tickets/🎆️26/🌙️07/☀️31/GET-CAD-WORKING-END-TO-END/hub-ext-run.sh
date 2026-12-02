#!/bin/sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END"
R=/Users/ueli/Documents/semio
E="$R/✏️s/🔌️plugins/📐️cad/🧩️extensions"
G="$T/🗑️generated"; S="$G/hub-ext-summary.log"
run() { name=$1; dir=$2; shift 2; cd "$dir" && sh "$T/admit.sh" 4096 4 sh "$T/rust-native.sh" "$@" > "$G/hub-ext-$name.log" 2>&1; echo "$name exit $?" >> "$S"; }
for d in 🏢️aec-building 📐️spatial-shape 🏛️aec-building-structure 🔥️aec-building-energy; do run "$d" "$E/$d" test --workspace; done
run hub-cad "$R/🌎️hub" test -p semio-hub-cad -p semio-hub-cad-component -p semio-hub-stdio-cad
run dev-cad "$R/✏️s/🧑‍💻dev/📐️cad" test
run dev-cad-wasm "$R/✏️s/🧑‍💻dev/📐️cad" check --target wasm32-unknown-unknown
echo "ALL DONE" >> "$S"
