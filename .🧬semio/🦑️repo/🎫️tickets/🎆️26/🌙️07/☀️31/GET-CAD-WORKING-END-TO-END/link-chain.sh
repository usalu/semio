#!/bin/sh
# 🔗️ After carving-chain.sh: measures the linker of the consolidated cad test executables, one admitted cargo at a time (admit.sh 5120 MB, 2 cores), stops at the first non-zero exit (refusal 75, over-grant 137, build error).
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END
G="$T/🗑️generated"
P="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any"
while [ "$(wc -l < "$G/carve-chain.log" 2>/dev/null || echo 0)" -lt 3 ]; do pgrep -f carving-chain.sh >/dev/null || break; sleep 20; done
probe() { name=$1; dir=$2; shift 2; sh "$T/admit.sh" 5120 2 sh "$T/link-probe.sh" "$name" "$dir" "$@"; code=$?; echo "$name exit $code" >> "$G/link-chain.log"; [ $code -eq 0 ] || exit $code; }
probe editor-panes "$P/✏️editor/📦️packages/🦀️rust" test -p semio-s-artifact-cad-cad-editor --test cad_editor_panes --no-run
probe mutation-laws "$P/🧬️schema/🧬️mutations/📦️packages/🦀️rust" test -p semio-s-artifact-cad-cad-mutations --test cad_mutation_laws --no-run
probe model-laws "$P/🧬️schema/📦️packages/🦀️rust" test -p semio-s-artifact-cad-cad-model --test cad_model_laws --no-run
