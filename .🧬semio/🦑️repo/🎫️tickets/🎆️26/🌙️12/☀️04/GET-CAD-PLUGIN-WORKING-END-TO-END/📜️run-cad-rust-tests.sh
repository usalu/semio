#!/bin/sh
cd "$(git rev-parse --show-toplevel)" || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END"
N="$1"; R="$T/📜️run-cad-one.sh"
"$R" artifact "$N" test --no-fail-fast -p semio-s-artifact-cad-cad -p semio-s-artifact-cad-cad-interaction -p semio-s-artifact-cad-cad-inferences -p semio-s-artifact-cad-cad-transformation -p semio-s-artifact-cad-cad-interaction-spec &
"$R" guest "$N" check --target wasm32-unknown-unknown --lib -p semio-s-dev-cad &
wait
"$R" bridge "$N" test --no-fail-fast -p semio-cad-mutation-bridge
"$R" world "$N" test --no-fail-fast -p semio-os-infinite-world-model -p semio-os-infinite-world-bridge
"$R" structure "$N" test --no-fail-fast -p semio-s-plugin-cad-aec-structure -p semio-s-plugin-cad-aec-structure-component
"$R" building "$N" test --no-fail-fast -p semio-s-plugin-cad-aec-building -p semio-s-plugin-cad-aec-building-component
"$R" spatial "$N" test --no-fail-fast -p semio-s-plugin-cad-spatial-shape -p semio-s-plugin-cad-spatial-shape-component
"$R" energy "$N" test --no-fail-fast -p semio-s-plugin-cad-aec-energy -p semio-s-plugin-cad-aec-energy-component
