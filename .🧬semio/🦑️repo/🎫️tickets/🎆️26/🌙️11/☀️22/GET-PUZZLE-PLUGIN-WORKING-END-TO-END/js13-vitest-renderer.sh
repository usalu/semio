#!/usr/bin/env bash
E="/home/deck/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine"
T="$(cd "$(dirname "$0")" && pwd)/🗑️generated"
export SEMIO_TEST_LEVEL=long
export SEMIO_VITEST_POLICY="{\"version\":1,\"cwd\":\"$E\",\"toolPath\":\"/home/deck/semio/node_modules/vitest/vitest.mjs\",\"runtime\":\"node\",\"coverageRuntime\":\"node\",\"cacheRoot\":\"$T/js13-vite-cache\",\"coverageDirectory\":\"$T/js13-vite-cov\",\"budgetMs\":900000,\"maxWorkers\":2}"
cd "$E/🎯️targets/⚛️react/🧪️tests/🎚️config" && repo capacity run --memory="${JS13_MEMORY:-1500}" -- repo tools exec --light node -- /home/deck/semio/node_modules/vitest/vitest.mjs run --config 🟦️.ts "$@"
