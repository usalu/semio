#!/bin/sh
# 🧪️ Runs the four fixture-based editor suites one admitted run each (2800 MB), per-process peaks in generated/link-fixture-suite-<name>.txt, output in link-fixture-suite-<name>.log, one result line per suite in generated/fixture-suites.log.
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END
E="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"
for s in "$@"; do
  sh "$T/admit.sh" 2800 2 sh "$T/link-probe.sh" fixture-suite-$s "$E" test -p semio-s-artifact-cad-cad-editor --test cad_editor_$s -- --test-threads=1
  echo "suite-$s exit $? $(date +%T)" >> "$T/🗑️generated/fixture-suites.log"
done
