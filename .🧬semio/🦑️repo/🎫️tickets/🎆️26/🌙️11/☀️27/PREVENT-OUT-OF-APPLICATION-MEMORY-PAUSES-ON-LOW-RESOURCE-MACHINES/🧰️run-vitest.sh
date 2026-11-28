#!/usr/bin/env bash
# 🧰️ run-vitest.sh <label> <suite filter> [assets,...] — one vitest run of a staffage suite through the capacity queue, output in 🗑️generated/<label>.{log,json}
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../../../../../.." && pwd)"
S="$ROOT/🎓️teaching/🏛️architecture/🧍️staffage"
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
mkdir -p "$HERE/🗑️generated"
cd "$ROOT" && SEMIO_STAFFAGE_MODEL_ASSETS="${3:-}" repo capacity run --memory=3600 -- timeout 5400 "$BUN" node_modules/vitest/vitest.mjs run --configLoader native --maxWorkers=1 --reporter=default --reporter=json --outputFile.json="$HERE/🗑️generated/$1.json" --config "$S/🧪️tests/🎚️config/🟦️.ts" "$2" --testTimeout=3600000 --hookTimeout=3600000 > "$HERE/🗑️generated/$1.log" 2>&1
echo "exit $?" >> "$HERE/🗑️generated/$1.log"
