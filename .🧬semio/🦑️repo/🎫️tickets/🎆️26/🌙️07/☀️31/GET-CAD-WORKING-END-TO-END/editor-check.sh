#!/bin/sh
# 🔎️ ONE admitted type-check of all editor test targets (no codegen, no link): output in generated/editor-check.log.
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END
E="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"
cd "$E" && sh /Users/ueli/t/cad-bin/rust-native.sh check -p semio-s-artifact-cad-cad-editor --tests --keep-going --message-format short > "$T/🗑️generated/editor-check.log" 2>&1
echo "check exit $?" >> "$T/🗑️generated/editor-check.log"
