#!/bin/sh
# 🕸️ Type-checks the five norm components for wasm32, directly after build pause group B: their release component pass (wasm32-wasip2), then the four crates the wasm32-unknown-unknown release jobs link (editor, surface, graph, puzzle).
# Rule for every run: never narrow the -p list.
# Output: 🗑️generated/rustB-wasm-check.txt
set -u
TICKET=$(cd "$(dirname "$0")" && pwd)
REPO=$(cd "$TICKET/../../../../../../.." && pwd)
OUT="$TICKET/🗑️generated"
packages=""
for p in norm norm-energy norm-eurocode norm-eurocode-materials norm-eurocode-structural; do packages="$packages -p semio-hub-$p-component"; done
cd "$REPO" || exit 1
: > "$OUT/rustB-wasm-check.txt"
check() {
  label=$1 manifest=$2 target=$3
  shift 3
  repo capacity run --memory=2500 --cpu=4 -- repo cargo --store=shared --configuration=release --parallelism=4 --language=en -- check --manifest-path "$manifest" --target "$target" "$@" --keep-going >> "$OUT/rustB-wasm-check.txt" 2>&1
  echo "wasm-check $label exit $?" >> "$OUT/rustB-patched-batches.txt"
}
check norm-components 🌎️hub/Cargo.toml wasm32-wasip2 $packages
check engines 🧰️framework/Cargo.toml wasm32-unknown-unknown -p semio-framework-editor-component -p semio-framework-surface-component -p semio-os-node-graph-component
check puzzle 🌎️hub/Cargo.toml wasm32-unknown-unknown -p semio-hub-puzzle-component
