#!/bin/bash
# usage: vt.sh <package cwd> <config> [vitest args]
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS/🗑️generated/gate"
cwd="$1"; cfg="$2"; shift 2
export SEMIO_VITEST_POLICY="{\"version\":1,\"cwd\":\"$cwd\",\"toolPath\":\"/Users/ueli/Documents/semio/node_modules/vitest/vitest.mjs\",\"runtime\":\"node\",\"coverageRuntime\":\"node\",\"cacheRoot\":\"$T/cache\",\"coverageDirectory\":\"$T/cache/cov\",\"budgetMs\":120000,\"maxWorkers\":2}"
export SEMIO_TICKET_DIR="$T/.."
cd "$cwd" && exec node /Users/ueli/Documents/semio/node_modules/vitest/vitest.mjs run --configLoader native --config "$cfg" --maxWorkers 2 "$@"
