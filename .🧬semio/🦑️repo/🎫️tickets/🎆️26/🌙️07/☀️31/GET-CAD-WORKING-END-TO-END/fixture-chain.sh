#!/bin/sh
# 🧱️ Step-by-step proof of the cad editor fixture crates, every step admitted (light slot for the check, heavy slot after): 1 check of the four fixture crates, 2 build of them, 3 the commands test program with the phase sampler. Logs in generated/fixture-<step>.log; per-process peaks in generated/link-fixture-<step>.txt; the result lines in generated/fixture-chain.log.
# Usage: fixture-chain.sh [check|build|commands]...
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END
G="$T/🗑️generated"
E="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"
P="-p semio-s-artifact-cad-cad-editor-fixture-dispatch -p semio-s-artifact-cad-cad-editor-fixture-actions -p semio-s-artifact-cad-cad-editor-fixture-history -p semio-s-artifact-cad-cad-editor-fixture-media -p semio-s-artifact-cad-cad-editor-fixture-view"
for step in "$@"; do
  case $step in
    check) sh "$T/admit.sh" 1536 2 sh "$T/link-probe.sh" fixture-check "$E" check $P --message-format short; code=$?;;
    build) sh "$T/admit.sh" 3584 2 sh "$T/link-probe.sh" fixture-build "$E" build $P --message-format short; code=$?;;
    commands)
      sh "$T/phase-sampler.sh" cad_editor_commands "$G/phase.tsv" & sampler=$!
      sh "$T/admit.sh" 5120 2 sh "$T/link-probe.sh" fixture-commands "$E" test -p semio-s-artifact-cad-cad-editor --test cad_editor_commands --no-run --message-format short; code=$?
      kill $sampler 2>/dev/null;;
  esac
  echo "fixture-$step exit $code $(date +%T)" >> "$G/fixture-chain.log"
  [ "$code" -eq 0 ] || exit $code
done
