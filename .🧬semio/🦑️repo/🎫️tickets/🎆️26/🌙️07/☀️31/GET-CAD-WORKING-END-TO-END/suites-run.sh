#!/bin/sh
# 🧪️ Runs the carved editor test targets one admitted run each (SUITE_MB, default 4000: the request must fit what the host can carry; the tree may grow to 200 percent, capped at CAD_CAP_MB and the declared carving budget), sequentially so only one final link exists at a time. Groups: commands, import, history, view, all; or a target suffix such as commands_lanes. Per-process peaks in generated/link-fixture-suite-<target>.txt, output in link-fixture-suite-<target>.log, one result line per target in generated/fixture-suites.log.
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END
E="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"
export CAD_CAP_MB=${CAD_CAP_MB:-7800} CAD_OVER_PCT=${CAD_OVER_PCT:-200}
expand() { case "$1" in
  commands) echo commands_lanes commands_operations commands_engagement commands_authority;;
  import) echo import_progress import_media;;
  history) echo history_convergence history_forest;;
  view) echo view_model view_scene view_example;;
  all) echo commands_lanes commands_operations commands_engagement commands_authority import_progress import_media history_convergence history_forest view_model view_scene view_example;;
  *) echo "$1";; esac; }
for g in "$@"; do for s in $(expand "$g"); do
  sh "$T/admit.sh" ${SUITE_MB:-4000} ${SUITE_CORES:-1} sh "$T/link-probe.sh" fixture-suite-$s "$E" test -p semio-s-artifact-cad-cad-editor --test cad_editor_$s -- --test-threads=1
  echo "suite-$s exit $? $(date +%T)" >> "$T/🗑️generated/fixture-suites.log"
done; done
