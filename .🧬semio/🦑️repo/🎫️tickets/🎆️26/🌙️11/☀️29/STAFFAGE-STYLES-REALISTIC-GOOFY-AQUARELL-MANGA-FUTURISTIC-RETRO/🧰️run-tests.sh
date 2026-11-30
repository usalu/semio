#!/usr/bin/env bash
# Runs vitest of the staffage package under the capacity grant: run-tests.sh <vitest args>, e.g. run-tests.sh run 🧪️tests/🎭️style-schema
set -euo pipefail
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
ROOT="/Users/ueli/Documents/semio"
cd "$ROOT/🎓️teaching/🏛️architecture/🧍️staffage/📦️packages/🟦️typescript"
SEMIO_TEST_LEVEL=${SEMIO_TEST_LEVEL:-long} exec "$BUN" "$ROOT/node_modules/vitest/vitest.mjs" "$@" --config ../../🧪️tests/🎚️config/🟦️.ts
