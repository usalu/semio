#!/bin/sh
# 📏️ The FIRST carved editor test crate, one admitted run: cad_editor_history (compile + link, one compiler thread), per-process peaks by crate name.
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END
E="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"
sh "$T/admit.sh" 5120 2 sh "$T/link-probe.sh" suite-history "$E" test -p semio-s-artifact-cad-cad-editor --test cad_editor_history
echo "suite-history exit $?" >> "$T/🗑️generated/probe-chain.log"
