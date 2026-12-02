#!/bin/sh
# 📥️ Runs the cad_editor_import suite (import_and_progress, geometry media, load budget) as one admitted run; output in 🗑️generated/import-suite.log, one result line in 🗑️generated/import-runs.log.
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END
E="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"
export CAD_CAP_MB=${CAD_CAP_MB:-7000}
sh "$T/admit.sh" ${SUITE_MB:-4500} 2 sh "$T/link-probe.sh" import-suite "$E" test -p semio-s-artifact-cad-cad-editor --test cad_editor_import "$@" -- --test-threads=1
echo "import-suite exit $? $(date +%T) $*" >> "$T/🗑️generated/import-runs.log"
