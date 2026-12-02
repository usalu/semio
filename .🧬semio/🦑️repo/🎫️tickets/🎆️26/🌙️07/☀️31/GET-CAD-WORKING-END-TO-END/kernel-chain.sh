#!/bin/sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END"
cd /Users/ueli/Documents/semio/✏️s
sh "$T/admit.sh" 4000 4 sh "$T/rust-native.sh" test -p semio-s-artifact-cad-cad-interaction --lib every_interaction_commits > "$T/🗑️generated/kernel-2.log" 2>&1; echo EXIT $? >> "$T/🗑️generated/kernel-2.log"
cd /Users/ueli/Documents/semio/🧰️framework
sh "$T/admit.sh" 3000 3 sh "$T/rust-native.sh" test -p semio-framework-3d-brep-sweep --lib loft > "$T/🗑️generated/kernel-3.log" 2>&1; echo EXIT $? >> "$T/🗑️generated/kernel-3.log"
KB1_THREADS=2 sh "$T/admit.sh" 3000 2 sh "$T/rust-native.sh" test -p semio-framework-3d-brep-boolean --lib boolean_differential_matrix > "$T/🗑️generated/kernel-4.log" 2>&1; echo EXIT $? >> "$T/🗑️generated/kernel-4.log"
