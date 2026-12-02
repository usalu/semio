#!/bin/sh
# 🔬️ Runs the single failing presence-close test with retire_step receipt diagnostics, one admitted run.
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END
E="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"
sh "$T/admit.sh" 4000 1 sh "$T/link-probe.sh" retire-probe "$E" test -p semio-s-artifact-cad-cad-editor --test cad_editor_commands_lanes -- --test-threads=1 retained_cad_presence_close_empty_lanes_have_exact_owners --nocapture
echo "retire-probe exit $? $(date +%T)" >> "$T/🗑️generated/retire-probe.out"
