#!/bin/sh
# 🧪️ Runs the two stage regression tests natively (pane addressed by window surface id; STL size check overflow) through the heavy slot.
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad"
sh "$(dirname "$0")/admit.sh" 4096 3 sh "$(dirname "$0")/rust-native.sh" test -p semio-s-artifact-cad-cad-editor --lib pane_addressed > "$(dirname "$0")/🗑️generated/stage-native-pane.log" 2>&1; echo "pane exit $?" >> "$(dirname "$0")/🗑️generated/stage-native-pane.log"
sh "$(dirname "$0")/admit.sh" 4096 3 sh "$(dirname "$0")/rust-native.sh" test -p semio-s-artifact-cad-cad-io --lib sniff_never_overflows > "$(dirname "$0")/🗑️generated/stage-native-sniff.log" 2>&1; echo "sniff exit $?" >> "$(dirname "$0")/🗑️generated/stage-native-sniff.log"
