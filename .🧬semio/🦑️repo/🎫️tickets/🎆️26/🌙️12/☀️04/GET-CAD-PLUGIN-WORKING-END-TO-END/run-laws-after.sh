#!/bin/sh
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END"
cd /Users/ueli/Documents/semio
while [ ! -f "$T/🗑️generated/r43-assembly.txt" ] || ! grep -q "^exit" "$T/🗑️generated/r43-assembly.txt"; do sleep 20; done
sh "$T/retry-transient.sh" r45-laws.txt test-file -- "🌎️hub/🧪️tests/🔬️bin-unit/🧭️open-plan/🔬️unit/📐️cad-convergence-laws/🦀️.rs"
