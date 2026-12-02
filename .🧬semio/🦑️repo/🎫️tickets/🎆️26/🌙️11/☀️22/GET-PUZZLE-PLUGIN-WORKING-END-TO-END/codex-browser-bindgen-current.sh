#!/usr/bin/env bash
set -eu

ticket="$(cd "$(dirname "$0")" && pwd)"
output="$ticket/🗑️generated"
package="$output/codex-browser-pkg-current"
compiler="$PWD/.cache/b/r/m/cargo/home/bin/wasm-bindgen"
input="${PUZZLE_BROWSER_BINDGEN_INPUT:-$output/current-browser-nodebug.wasm}"

RAYON_NUM_THREADS=1 MALLOC_ARENA_MAX=2 LD_PRELOAD="${PUZZLE_BROWSER_BINDGEN_ALLOCATOR:-}" "$compiler" "$input" \
  --out-dir "$package" --typescript --target web --out-name semio_puzzle \
  --no-demangle --remove-name-section --remove-producers-section \
  > "$output/codex-browser-bindgen-retry.log" 2>&1

exec repo tools exec --light node -- "$ticket/ui-wasm-smoke.mjs" "$package" \
  "$output/🏗️nakagin-capsule-tower-painted.json" > "$output/codex-browser-wasm-smoke-current.log" 2>&1
