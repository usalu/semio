#!/usr/bin/env bash
# 🔎 Reruns one editor-probe scenario against an existing verification output with guest runtime diagnostics enabled.
# Usage: claude-run-diag.sh <output-dir> <log> <probe flags...>; env PUZZLE_LOCALE / PUZZLE_OWNED_NODES pass through.
set -u
ticket=$(cd "$(dirname "$0")" && pwd)
cd "$(git -C "$ticket" rev-parse --show-toplevel)"
output=$1 log=$2; shift 2
repo capacity run --memory=2350 --cpu=1 -- repo tools exec --light node -- --v8-pool-size=1 --experimental-wasm-jspi --import "$ticket/guest-enable-runtime-diagnostics.mjs" \
  "$ticket/guest-sync-output.mjs" "$output/editor-probe.mjs" "$output/🌉️bridge.js" 's.puzzle.puzzle2d@1/*#editor' "$@" > "$log" 2>&1
echo "exit $?"
