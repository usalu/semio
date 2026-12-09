#!/bin/sh
cd "$(git rev-parse --show-toplevel)" || exit 1
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/🗑️generated"
N="$1"; shift
verdict() { grep -qE "^test result|error(\[E[0-9]+\])?: could not compile|^error\[E" "$1"; }
run() {
  name="$1"; shift; n=0; L="$G/$name-$N.log"
  while :; do
    repo cargo --store=shared --configuration=prototype --parallelism=3 -- "$@" > "$L" 2>&1
    rc=$?
    if [ "$n" -lt 300 ] && { [ "$rc" != 0 ] && ! grep -qE "^error\[E|^test .* FAILED" "$L" || grep -q 'source identity changed' "$L"; } && ! { [ "$rc" = 101 ] && grep -q "^test result: FAILED" "$L"; }; then
      n=$((n+1)); sleep 60; continue
    fi
    echo "exit $rc" >> "$L"; return $rc
  done
}
for step in "$@"; do
  case "$step" in
    world) run world test --no-fail-fast -p semio-os-infinite-world-model -p semio-os-infinite-world-bridge ;;
    artifact) run artifact test --no-fail-fast -p semio-s-artifact-cad-cad -p semio-s-artifact-cad-cad-interaction -p semio-s-artifact-cad-cad-inferences -p semio-s-artifact-cad-cad-transformation -p semio-s-artifact-cad-cad-interaction-spec ;;
    structure) run structure test --no-fail-fast -p semio-s-plugin-cad-aec-structure -p semio-s-plugin-cad-aec-structure-component ;;
    building) run building test --no-fail-fast -p semio-s-plugin-cad-aec-building -p semio-s-plugin-cad-aec-building-component ;;
    spatial) run spatial test --no-fail-fast -p semio-s-plugin-cad-spatial-shape -p semio-s-plugin-cad-spatial-shape-component ;;
    energy) run energy test --no-fail-fast -p semio-s-plugin-cad-aec-energy -p semio-s-plugin-cad-aec-energy-component ;;
    guest) run guest check --target wasm32-unknown-unknown --lib -p semio-s-dev-cad ;;
  esac
done
