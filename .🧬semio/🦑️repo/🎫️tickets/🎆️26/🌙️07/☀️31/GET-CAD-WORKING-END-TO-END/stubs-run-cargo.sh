#!/bin/sh
# Runs this ticket's narrow cargo tests one after another (one cargo at a time), each into its own log.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END"
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad" || exit 1
until grep -q '^EXIT' "$T/🗑️generated/stubs-io-test.log" 2>/dev/null; do sleep 5; done
run() { name="$1"; shift; sh "$T/rust-native.sh" test "$@" > "$T/🗑️generated/stubs-$name.log" 2>&1; echo "EXIT $?" >> "$T/🗑️generated/stubs-$name.log"; }
run spec -p semio-s-artifact-cad-cad-interaction-spec --lib
run inferences -p semio-s-artifact-cad-cad-inferences --lib
run mutations -p semio-s-artifact-cad-cad-mutations --lib outcome_vectors
run editor -p semio-s-artifact-cad-cad --test cad_editor_unit pane_addressed
echo done > "$T/🗑️generated/stubs-run-cargo.done"
