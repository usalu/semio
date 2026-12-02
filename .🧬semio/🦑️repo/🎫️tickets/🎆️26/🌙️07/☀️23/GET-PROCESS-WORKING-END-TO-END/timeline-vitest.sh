#!/bin/sh
set -eu
ROOT="/Users/ueli/Documents/semio"
T="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
PKG="$ROOT/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript"
CONFIG="$ROOT/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts"
export SEMIO_TEST_LEVEL=long
export SEMIO_VITEST_POLICY="{\"version\":1,\"cwd\":\"$PKG\",\"toolPath\":\"$ROOT/node_modules/vitest/vitest.mjs\",\"runtime\":\"bun\",\"coverageRuntime\":\"bun\",\"cacheRoot\":\"$T/🗑️generated/vitest-cache\",\"coverageDirectory\":\"$T/🗑️generated/vitest-coverage\",\"budgetMs\":240000,\"maxWorkers\":1}"
exec repo tools exec bun -- "$ROOT/node_modules/vitest/vitest.mjs" run --config "$CONFIG" '🗣️Interpreter/🟦️.tsx' -t 'dispatches the mounted tree drop' --maxWorkers=1
