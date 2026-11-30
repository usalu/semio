#!/usr/bin/env bash
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
ROOT="/Users/ueli/Documents/semio"
cd "$ROOT/🧰️framework/🔨️modules/🧊️3d/📦️packages/🟦️typescript"
SEMIO_TEST_LEVEL=${SEMIO_TEST_LEVEL:-long} exec "$BUN" "$ROOT/node_modules/vitest/vitest.mjs" "$@" --config ../../🧪️tests/🎚️config/🟦️.ts
