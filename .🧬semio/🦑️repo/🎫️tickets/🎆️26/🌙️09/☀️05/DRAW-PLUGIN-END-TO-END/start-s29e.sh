#!/bin/sh
# ⏱️ Waits up to ten minutes for the drawing Cargo.toml test-profile edit, then runs exactly one build-stage-serve-matrix round s29e.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
G="$T/🗑️generated"
for i in $(seq 1 60); do grep -q "profile.dev.package.semio-s-artifact-draw-drawing-editor-tests" "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml" && break; sleep 10; done
echo "start $(date +%T) profile_edit=$(grep -c 'profile.dev.package.semio-s-artifact-draw-drawing-editor-tests' '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml')" > "$G/s29e.timing"
sh "$T/final-e2e-29.sh" s29e > "$G/final-s29e.out" 2>&1
echo "end $(date +%T)" >> "$G/s29e.timing"
