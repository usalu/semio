#!/bin/sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END"
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad" || exit 1
until grep -q '^EXIT' "$T/🗑️generated/stubs-inferences2.log" 2>/dev/null; do sleep 5; done
sh "$T/rust-native.sh" test -p semio-s-artifact-cad-cad-editor --lib pane_addressed > "$T/🗑️generated/stubs-editor2.log" 2>&1; echo "EXIT $?" >> "$T/🗑️generated/stubs-editor2.log"
