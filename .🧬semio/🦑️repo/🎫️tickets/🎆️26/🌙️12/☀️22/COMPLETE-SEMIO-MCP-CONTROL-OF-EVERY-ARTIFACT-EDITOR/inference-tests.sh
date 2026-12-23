#!/bin/sh
# 🧪️ Owner D's tests in one go (wfc, energy simulation, declared inferences), one Cargo workspace after another in the shared build folder. sh inference-tests.sh; exits non-zero when a workspace fails.
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR"; W="✏️s/🔌️plugins/🀄️wfc/🗿️artifacts"; failed=0
run() { echo "=== $2"; sh "$T/native-cargo.sh" test --offline --no-fail-fast --manifest-path "$1/Cargo.toml" -p "$2" $3 || failed=1; }
run "$W/◻️2d" semio-s-artifact-wfc-2d
run "$W/🔲️grid2d" semio-s-artifact-wfc-grid2d
run "$W/🧱️grid3d" semio-s-artifact-wfc-grid3d
run "$W/🧊️3d" semio-s-artifact-wfc-3d
run "$W/🖼️bitmap" semio-s-artifact-wfc-bitmap
run "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model" semio-s-artifact-energy-model-session "--lib inference"
run "✏️s" semio-s-declared-inference
exit $failed
