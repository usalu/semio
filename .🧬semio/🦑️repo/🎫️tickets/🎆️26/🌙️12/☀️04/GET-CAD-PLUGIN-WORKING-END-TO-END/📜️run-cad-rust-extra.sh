#!/bin/sh
cd "$(git rev-parse --show-toplevel)" || exit 1
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/🗑️generated"
N="$1"
run() {
  name="$1"; shift
  while :; do
    repo cargo --store=shared --configuration=prototype -- "$@" > "$G/$name-$N.log" 2>&1
    rc=$?
    echo "exit $rc" >> "$G/$name-$N.log"
    grep -q 'source identity changed' "$G/$name-$N.log" || return $rc
  done
}
run world test --no-fail-fast -p semio-os-infinite-world-model -p semio-os-infinite-world-bridge
run wasm check --target wasm32-unknown-unknown --lib -p semio-s-artifact-cad-cad
