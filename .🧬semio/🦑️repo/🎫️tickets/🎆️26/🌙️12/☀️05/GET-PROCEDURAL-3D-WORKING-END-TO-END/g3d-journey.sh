#!/bin/sh
# 🧭️ Runs one generation3d journey test file (en and de) against the served 6018 without the graph; usage: g3d-journey.sh <journey-dir>.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END"
J="✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧪️tests"
export SEMIO_TEST_SERVICE_ORIGIN="${SEMIO_TEST_SERVICE_ORIGIN:-http://127.0.0.1:6018}" PLAYWRIGHT_BROWSERS_PATH="$PWD/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright"
BUN="$(ls "$PWD"/.cache/b/t/m/bun/*/bun | head -1)"
SEMIO_TEST_ARTIFACT_DIR="$PWD/$T/🗑️generated" timeout 600 "$BUN" test "./$J/$1/🟦️.ts" 2>&1 | tee "$T/🗑️generated/journey-$1.log" | tail -${2:-40}
