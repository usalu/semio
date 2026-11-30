#!/bin/sh
# 🧪 wgpu-reveal agent: runs the React interpreter law under vitest (jsdom), same binding as reveal-delay-preference-vitest.sh.
R="/Users/ueli/Documents/semio"; T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"; OUT="$T/🗑️generated"
BUN=$(ls -d ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
PKG="$R/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript"
VITEST=$(ls "$R"/.cache/b/d/m/j/*/node_modules/vitest/vitest.mjs | head -1)
mkdir -p "$OUT/vitest-cache"
export SEMIO_TEST_LEVEL=long
export SEMIO_VITEST_POLICY="{\"version\":1,\"cwd\":\"$PKG\",\"toolPath\":\"$VITEST\",\"runtime\":\"$BUN\",\"coverageRuntime\":\"$BUN\",\"cacheRoot\":\"$OUT/vitest-cache\",\"coverageDirectory\":\"$OUT/vitest-cache/coverage\",\"budgetMs\":300000,\"maxWorkers\":2}"
cd "$PKG" || exit 1
"$BUN" "$VITEST" run --config ../../🧪️tests/🎚️config/🟦️.ts --configLoader native --testTimeout 300000 --maxWorkers=2 --reporter=verbose "$@" > "$OUT/wgpu-reveal-vitest.log" 2>&1
echo "exit $?" >> "$OUT/wgpu-reveal-vitest.log"
