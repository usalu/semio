#!/bin/sh
cd "$(git rev-parse --show-toplevel)" || exit 1
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/🗑️generated"
N="$1"
while :; do
  repo cargo --store=shared --configuration=prototype -- test --no-fail-fast -p semio-s-artifact-cad-cad -p semio-s-artifact-cad-cad-interaction -p semio-s-artifact-cad-cad-inferences -p semio-s-artifact-cad-cad-transformation -p semio-s-artifact-cad-cad-interaction-spec > "$G/artifact-$N.log" 2>&1
  rc=$?; echo "exit $rc" >> "$G/artifact-$N.log"
  grep -q 'source identity changed' "$G/artifact-$N.log" || exit $rc
done
