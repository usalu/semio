#!/bin/sh
# usage: ux-vitest.sh <filter> : runs the renderer (or "ui") vitest config on matching files with a ticket-local cache
R=/Users/ueli/Documents/semio; T="$(cd "$(dirname "$0")" && pwd)"; C="$R/$CONFIG"
export SEMIO_VITEST_POLICY="{\"version\":1,\"cwd\":\"$R\",\"toolPath\":\"$R/node_modules/vitest/vitest.mjs\",\"runtime\":\"bun\",\"coverageRuntime\":\"node\",\"cacheRoot\":\"$T/🗑️generated/ux/vite\",\"coverageDirectory\":\"$T/🗑️generated/ux/coverage\",\"budgetMs\":300000}"
cd "$R" && SEMIO_LANGUAGE=en repo tools exec --light bun -- x vitest run --config "$C" "$@"
