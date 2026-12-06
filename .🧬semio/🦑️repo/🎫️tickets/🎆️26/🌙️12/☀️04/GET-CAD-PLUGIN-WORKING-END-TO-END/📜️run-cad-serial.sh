#!/bin/sh
cd "$(git rev-parse --show-toplevel)" || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END"
N="$1"; R="$T/📜️run-cad-one.sh"
"$R" bridge "$N" test --no-fail-fast -p semio-cad-mutation-bridge
"$R" world "$N" test --no-fail-fast -p semio-os-infinite-world-model -p semio-os-infinite-world-bridge
