#!/bin/sh
# One World3dHost or renderer-engine suite with the react vitest config, from the repo root: sh cad-vitest-world3d.sh <file> <name>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END"
export SEMIO_TEST_LEVEL=long
export SEMIO_VITEST_POLICY="{\"version\":1,\"cwd\":\"$PWD\",\"toolPath\":\"$PWD/node_modules/.bin/vitest\",\"runtime\":\"node\",\"coverageRuntime\":\"node\",\"cacheRoot\":\"$PWD/$T/🗑️generated/vitest-cache\",\"coverageDirectory\":\"$PWD/$T/🗑️generated/vitest-coverage\",\"budgetMs\":300000}"
SEMIO_CAD_ONLY_FILE="$1" sh "$T/cad-vitest-run.sh" "" "$2" "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts"
