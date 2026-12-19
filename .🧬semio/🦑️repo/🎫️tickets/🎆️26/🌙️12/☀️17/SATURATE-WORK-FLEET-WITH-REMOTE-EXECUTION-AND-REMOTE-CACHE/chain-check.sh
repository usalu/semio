#!/bin/bash
cd /Users/ueli/Documents/semio
G="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/🗑️generated"
P="✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📦️packages/🦀️rust/Cargo.toml"
run() { env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo cargo --store=shared --configuration=prototype -- "$@" --message-format short; }
run check -p semio-s-plugin-flow-draw -p semio-os-flow -p semio-framework-artifact-flow-flow > "$G/chain.log" 2>&1; echo "A $?"
run check --manifest-path "$P" > "$G/puzzle.log" 2>&1; echo "B $?"
run check --target wasm32-unknown-unknown -p semio-os-flow-drawing -p semio-os-flow -p semio-framework-artifact-flow-flow > "$G/wasm.log" 2>&1; echo "C $?"
run check --manifest-path "$P" --target wasm32-unknown-unknown > "$G/puzzle-wasm.log" 2>&1; echo "D $?"
echo ALLDONE
