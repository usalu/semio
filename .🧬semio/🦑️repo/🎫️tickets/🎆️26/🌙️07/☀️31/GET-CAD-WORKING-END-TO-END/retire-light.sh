#!/bin/sh
# 🔬️ Runs the framework job-context fixture-caller close laws (light slot) to see whether the receipt equals the observed heap without any CAD code.
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END
sh "$T/admit.sh" 1536 1 sh "$T/link-probe.sh" retire-light "/Users/ueli/Documents/semio/🧰️framework" test -p semio-framework-job-context --lib original_physical_laws -- --nocapture --test-threads=1
echo "retire-light exit $? $(date +%T)" >> "$T/🗑️generated/retire-light.out"
