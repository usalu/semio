#!/bin/sh
# 🧪️ Rust checks and tests of the node graph marks. Run as `sh <ticket>/one-cargo.sh sh <ticket>/marks/verify-rust.sh`.
export SEMIO_LANGUAGE=en
cd /Users/ueli/Documents/semio || exit 1
T="${0%/marks/verify-rust.sh}"
out="$T/🗑️generated"
mkdir -p "$out"
run() {
  name="$1"; shift
  repo cargo --store=shared --configuration=prototype --parallelism=3 -- "$@" > "$out/marks-$name.txt" 2>&1
  echo "$name EXIT $?"
}
run test-scene test -p semio-ui-scene-node-graph
run test-dag-host test -p semio-os-infinite-board-dag-host --features testkit --test board_dag_host_marks --test board_dag_host_edit_rows --test board_dag_host_wire_edit
run test-dag-model test -p semio-os-infinite-board-dag-model --features testkit --test board_dag_model_edit_rows
run check-renderers check -p semio-os-node-graph -p semio-renderer-wgpu-engine-graph -p semio-os-flow-wasm
run check-shell check -p semio-renderer-wgpu
