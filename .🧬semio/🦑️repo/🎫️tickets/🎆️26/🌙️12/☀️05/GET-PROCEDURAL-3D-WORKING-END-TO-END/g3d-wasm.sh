#!/bin/sh
# 🕸️ Builds the three wasm engines the shared Vite inputs require, one at a time; status in generated/g3d-wasm.status.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END"; G="$T/🗑️generated"; S="$G/g3d-wasm.status"
OS="🧰️framework/🛍️products/💻️os/🔨️modules"
echo "[wasm] deps start $(date +%T)" >> "$S"
G3D_NATIVE_ONLINE=1 sh "$T/g3d-stage.sh" deps-wasm "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/📜️script.ts" sync wasm > "$G/g3d-stage-deps-wasm.out" 2>&1; rc=$?; echo "[wasm] deps rc=$rc $(date +%T)" >> "$S"; [ $rc = 0 ] || exit $rc
for row in "wasm-surface:🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust" "wasm-editor:🧰️framework/🔨️modules/✍️editor/📦️packages/🦀️rust" "wasm-node-graph:$OS/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust"; do
  name="${row%%:*}"; dir="${row#*:}"
  echo "[wasm] $name fetch $(date +%T)" >> "$S"
  repo cargo --store=shared --configuration=prototype -- fetch --locked --manifest-path "$dir/Cargo.toml" > "$G/g3d-fetch-$name.out" 2>&1
  echo "[wasm] $name start $(date +%T)" >> "$S"
  sh "$T/g3d-stage.sh" "$name" "$dir/📜️script.ts" wasm > "$G/g3d-stage-$name.out" 2>&1; rc=$?
  echo "[wasm] $name rc=$rc $(date +%T)" >> "$S"; [ $rc = 0 ] || exit $rc
done
echo "[wasm] done" >> "$S"
