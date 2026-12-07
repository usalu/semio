#!/bin/sh
cd "$(git rev-parse --show-toplevel)" || exit 1
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/🗑️generated"
N="$1"; shift
run() {
  name="$1"; shift
  n=0
  while :; do
    repo cargo --store=shared --configuration=prototype --parallelism=3 -- "$@" > "$G/$name-$N.log" 2>&1
    rc=$?
    { [ "$rc" = 3 ] || grep -qE "signal: (9|15)|SIGKILL|SIGTERM" "$G/$name-$N.log" || [ "$rc" = 137 ] || [ "$rc" = 143 ] || grep -q 'source identity changed' "$G/$name-$N.log"; } && [ "$n" -lt 30 ] && { n=$((n+1)); continue; }
    echo "exit $rc" >> "$G/$name-$N.log"
    return $rc
  done
}
for step in "$@"; do
  case "$step" in
    bridge) run bridge test --no-fail-fast -p semio-cad-mutation-bridge ;;
    world) run world test --no-fail-fast -p semio-os-infinite-world-model -p semio-os-infinite-world-bridge ;;
    guest) run guest test --no-fail-fast --target wasm32-unknown-unknown --lib --no-run -p semio-s-dev-cad ;;
    artifact) run artifact test --no-fail-fast -p semio-s-artifact-cad-cad -p semio-s-artifact-cad-cad-interaction -p semio-s-artifact-cad-cad-inferences -p semio-s-artifact-cad-cad-transformation -p semio-s-artifact-cad-cad-interaction-spec ;;
    structure) run structure test --no-fail-fast -p semio-s-plugin-cad-aec-structure -p semio-s-plugin-cad-aec-structure-component ;;
    building) run building test --no-fail-fast -p semio-s-plugin-cad-aec-building -p semio-s-plugin-cad-aec-building-component ;;
    spatial) run spatial test --no-fail-fast -p semio-s-plugin-cad-spatial-shape -p semio-s-plugin-cad-spatial-shape-component ;;
    energy) run energy test --no-fail-fast -p semio-s-plugin-cad-aec-energy -p semio-s-plugin-cad-aec-energy-component ;;
  esac
done
