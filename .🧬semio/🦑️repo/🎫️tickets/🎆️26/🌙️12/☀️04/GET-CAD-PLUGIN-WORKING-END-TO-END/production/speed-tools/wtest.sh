#!/bin/sh
# usage (from a tree root): wtest.sh <file...> : the react renderer vitest config over only these files
set -e
root=$(pwd)
export PATH="$HOME/.local/share/semio/launcher/bin:$PATH" SEMIO_TEST_LEVEL=long NODE_OPTIONS=--max-old-space-size=1400
export SEMIO_VITEST_POLICY="{\"version\":1,\"cwd\":\"$root\",\"toolPath\":\"$root/node_modules/.bin/vitest\",\"runtime\":\"node\",\"coverageRuntime\":\"node\",\"cacheRoot\":\"${TMPDIR:-/tmp}/semio-vc\",\"coverageDirectory\":\"${TMPDIR:-/tmp}/semio-vcov\",\"budgetMs\":300000}"
exec "$root/node_modules/.bin/vitest" run --config "$root/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts" --maxWorkers=1 "$@"
