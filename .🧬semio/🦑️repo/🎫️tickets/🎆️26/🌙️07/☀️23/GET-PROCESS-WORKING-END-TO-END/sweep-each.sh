#!/bin/sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
P=semio-s-artifact-process-process3d
for s in model mutations mut-stock mut-machines mut-steps model-diff inferences reference-solids io config presence kit commands harness viewer host examples; do
  "$T/native-tests-run.sh" "each-$s" -p "$P-$s" --no-fail-fast > "$T/🗑️generated/each-$s.sum" 2>&1
done
for s in metal wood concrete robotic; do
  "$T/native-tests-run.sh" "each-$s" -p "semio-s-plugin-process-$s" --no-fail-fast > "$T/🗑️generated/each-$s.sum" 2>&1
  "$T/native-tests-run.sh" "each-$s-component" -p "semio-s-plugin-process-$s-component" --no-fail-fast > "$T/🗑️generated/each-$s-component.sum" 2>&1
done
for p in semio-s-plugin-process-catalog-json-oracle semio-process-mutation-bridge; do
  "$T/native-tests-run.sh" "each-$p" -p "$p" --no-fail-fast > "$T/🗑️generated/each-$p.sum" 2>&1
done
echo done > "$T/🗑️generated/each-done"
