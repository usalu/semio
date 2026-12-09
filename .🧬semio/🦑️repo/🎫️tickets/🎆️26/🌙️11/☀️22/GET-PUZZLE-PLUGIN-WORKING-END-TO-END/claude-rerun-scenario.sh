#!/usr/bin/env bash
# 🎯 Rerun one Puzzle guest actor scenario against an existing verification output (rebuilding only the editor probe).
# Usage: claude-rerun-scenario.sh <verification-output-dir> <log> <app> <probe flags...>; env PUZZLE_LOCALE / PUZZLE_OWNED_NODES pass through.
set -u
ticket=$(cd "$(dirname "$0")" && pwd)
cd "$(git -C "$ticket" rev-parse --show-toplevel)"
output=$1 log=$2 app=$3; shift 3
repo capacity run --memory=512 --cpu=1 -- repo tools exec --light bun -- build --target=node --outfile "$output/editor-probe.mjs" "$ticket/guest-editor-probe.ts" > /dev/null || exit $?
repo capacity run --memory=2350 --cpu=1 -- repo tools exec --light node -- --v8-pool-size=1 --experimental-wasm-jspi \
  "$ticket/guest-sync-output.mjs" "$output/editor-probe.mjs" "$output/🌉️bridge.js" "$app" "$@" > "$log" 2>&1
echo "exit $?"
