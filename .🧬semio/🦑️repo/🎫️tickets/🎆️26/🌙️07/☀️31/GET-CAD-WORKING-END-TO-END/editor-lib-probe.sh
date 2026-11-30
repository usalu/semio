#!/bin/sh
# 🔬️ ONE admitted run: compile + link of the editor lib test executable with the per-process sampler of link-probe.sh (rustc vs ld share). rust-native env, one compiler thread (rustc-bound).
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END
E="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"
sed 's#CARGO_BUILD_RUSTC=rustc#CARGO_BUILD_RUSTC=/Users/ueli/t/cad-bin/rustc-bound#' "$T/link-probe.sh" > "$T/🗑️generated/link-probe-bound.sh"
sh "$T/admit.sh" 5120 2 sh "$T/🗑️generated/link-probe-bound.sh" editor-lib "$E" test -p semio-s-artifact-cad-cad-editor --lib --no-run
echo "editor-lib exit $?" >> "$T/🗑️generated/probe-chain.log"
