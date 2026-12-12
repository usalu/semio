#!/bin/bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
export SEMIO_COMMAND_COST_TRACE=1
bash "$T/dg-run.sh" a2d 2d -p semio-s-artifact-fem-2d-editor --test editor_app -- command_cost --test-threads=1 --nocapture
bash "$T/dg-run.sh" a3d 3d -p semio-s-artifact-fem-3d-editor --test editor_app -- command_cost --test-threads=1 --nocapture
bash "$T/dg-run.sh" m3d 3d -p semio-s-artifact-fem-3d-editor-model-window --lib
bash "$T/dg-run.sh" i2d 2d -p semio-s-artifact-fem-2d-editor-interaction --lib
echo done > "$T/🗑️generated/dg/chain.done"
