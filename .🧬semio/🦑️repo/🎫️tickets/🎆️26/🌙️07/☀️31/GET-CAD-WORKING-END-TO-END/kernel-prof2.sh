#!/bin/sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END"
cd /Users/ueli/Documents/semio/🧰️framework
RUST_TEST_NOCAPTURE=1 KB1_ONLY=sphere-cylinder-offset-fuse,torus-box-offset-x-fuse KB1_LIMIT=900 KB1_THREADS=2 sh "$T/admit.sh" 3000 2 sh "$T/rust-native.sh" test -p semio-framework-3d-brep-boolean --lib boolean_differential_matrix > "$T/🗑️generated/kernel-15.log" 2>&1; echo EXIT $? >> "$T/🗑️generated/kernel-15.log"
