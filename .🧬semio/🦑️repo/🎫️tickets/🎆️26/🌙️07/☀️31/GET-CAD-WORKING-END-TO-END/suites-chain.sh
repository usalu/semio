#!/bin/sh
# 🧩️ One waiter, one admitted cargo at a time: the four carved editor suites with tests (history, commands, import, view); per-process peaks in generated/link-suite-<name>.txt, cargo and test output in link-suite-<name>.log; result line in suites-chain.log.
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END
E="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"
for s in history commands import view; do
  sh "$T/admit.sh" 5120 2 sh "$T/link-probe.sh" suite-$s "$E" test -p semio-s-artifact-cad-cad-editor --test cad_editor_$s -- --test-threads=1
  echo "suite-$s exit $?" >> "$T/🗑️generated/suites-chain.log"
done
