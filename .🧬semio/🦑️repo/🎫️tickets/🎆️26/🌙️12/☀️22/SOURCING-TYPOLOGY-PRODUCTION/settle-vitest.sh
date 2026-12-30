#!/bin/bash
# 🧪️ S26 copy of table-a11y-vitest.sh. usage: settle-vitest.sh <os|ui> <log name> [vitest filters…]. Runs a renderer or UI vitest project with bun under an explicit Vitest policy.
set -euo pipefail
root=/Users/ueli/t/s26
case "$1" in
  os) package="$root/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript" ;;
  ui) package="$root/🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript" ;;
  *) exit 2 ;;
esac
log="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/SOURCING-TYPOLOGY-PRODUCTION/🗑️generated/settle/$2.log"
shift 2
bun=$(ls -t "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
export PATH="$(dirname "$bun"):$PATH"
cd "$package"
tool=$("$bun" -e 'console.log(require("path").join(require("path").dirname(Bun.resolveSync("vitest/package.json", process.cwd())), "vitest.mjs"))')
cache="$root/.cache/test/table-a11y"
export SEMIO_TEST_LEVEL="${SEMIO_TEST_LEVEL:-long}"
export SEMIO_VITEST_POLICY="{\"version\":1,\"cwd\":\"$package\",\"toolPath\":\"$tool\",\"runtime\":\"$bun\",\"coverageRuntime\":\"$bun\",\"cacheRoot\":\"$cache\",\"coverageDirectory\":\"$cache/coverage\",\"budgetMs\":600000}"
"$bun" "$tool" run --config ../../🧪️tests/🎚️config/🟦️.ts --configLoader native --testTimeout 120000 "$@" > "$log" 2>&1 && code=0 || code=$?
echo "VITEST EXIT $code"
grep -E "Test Files|Tests  |^ FAIL|^ +×|No test files|Startup Error" "$log" | head -40
