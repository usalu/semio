#!/bin/sh
until grep -q '^done' "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated/localization-6-test.log"; do sleep 10; done
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/📦️packages/🦀️rust"
sh "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/rust-native.sh" check --tests -p semio-s-artifact-cad-cad-kit -p semio-s-artifact-cad-cad-panels -p semio-s-artifact-cad-cad-modes -p semio-s-artifact-cad-cad-commands -p semio-s-artifact-cad-cad-interaction -p semio-s-artifact-cad-cad-editor > "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated/localization-7-check.log" 2>&1
echo done >> "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated/localization-7-check.log"
