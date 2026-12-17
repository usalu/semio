#!/bin/sh
# 🧭️ Runs the eight generation3d journeys one after another; summary in generated/journeys-all.status.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END"
for j in 🏔️mount 📚️examples 🔍️inspection 🧊️evaluate-mesh-workbench 📐️evaluate-box-fillet ✏️edit ↩️undo-redo 📤️export; do
  sh "$T/g3d-journey.sh" "$j" 5 > /dev/null 2>&1
  echo "$j: $(grep -a -E '^ *[0-9]+ (pass|fail)' "$T/🗑️generated/journey-$j.log" | tr '\n' ' ')" >> "$T/🗑️generated/journeys-all.status"
done
echo done >> "$T/🗑️generated/journeys-all.status"
