#!/usr/bin/env bash
set -eu

ticket="$(cd "$(dirname "$0")" && pwd)"
output="$ticket/🗑️generated"
package="$output/codex-browser-pkg-current"

PUZZLE_BROWSER_OUTPUT="$package" bash "$ticket/lweb-browser-build-noinc.sh" > "$output/codex-browser-wasm-current.log" 2>&1
exec repo tools exec --light node -- "$ticket/ui-wasm-smoke.mjs" "$package" \
  "$output/🏗️nakagin-capsule-tower-painted.json" > "$output/codex-browser-wasm-smoke-current.log" 2>&1
