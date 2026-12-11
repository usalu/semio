#!/usr/bin/env bash
# 🧪 Runs one renderer-engine Vitest file natively: gb2d-vitest.sh <file relative to the engine dir> -> 🗑️generated/gb2d/vitest.log
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated/gb2d"; mkdir -p "$G" /c/t/gb2d-vitest
E="/c/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine"
P="$E/🎯️targets/⚛️react/📦️packages/🟦️typescript"
cd "$P" || exit 2
W="$(cygpath -m "$P")"; TOOL="$(cygpath -m /c/semio/node_modules/.bin/vitest.exe)"
export SEMIO_TEST_LEVEL=standard SEMIO_VITEST_POLICY="{\"version\":1,\"cwd\":\"$W\",\"toolPath\":\"$TOOL\",\"runtime\":\"node\",\"coverageRuntime\":\"node\",\"cacheRoot\":\"C:/t/gb2d-vitest\",\"coverageDirectory\":\"C:/t/gb2d-vitest/coverage\",\"budgetMs\":120000}"
timeout 400 "$TOOL" run --configLoader bundle --config "../../🧪️tests/🎚️config/🟦️.ts" "$E/$1" > "$G/vitest.log" 2>&1
echo "rc=$?" >> "$G/vitest.log"; tail -30 "$G/vitest.log"
