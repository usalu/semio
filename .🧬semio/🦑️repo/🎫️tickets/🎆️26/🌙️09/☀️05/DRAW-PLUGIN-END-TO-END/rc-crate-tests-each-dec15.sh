#!/bin/sh
# 🧪️ Runs every retained-clone crate's cargo tests separately so one compile failure hides no other crate; usage: rc-crate-tests-each-dec15.sh <memory-mb>
D="$(dirname "$0")"
for n in native-dynamic-clone native-clone-engine native-array-backing retained-map-edit clone-source native-clone-backing native-cursor-backing original-slot retained-clone dynamic-clone-tests retained-clone-integration retained-map native-bounded-ordering clone-source-lease clone-source-testing paged-clone clone-selection; do
  "$D/rc-crate-tests-dec15.sh" "$1" "each-$n" -p "semio-framework-value-$n"
done
