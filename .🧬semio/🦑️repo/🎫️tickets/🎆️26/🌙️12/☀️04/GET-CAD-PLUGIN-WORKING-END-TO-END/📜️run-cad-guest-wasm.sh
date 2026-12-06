#!/bin/sh
cd "$(git rev-parse --show-toplevel)" || exit 1
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/🗑️generated"
while :; do
  repo cargo --store=shared --configuration=prototype -- check --target wasm32-unknown-unknown --lib -p semio-s-dev-cad > "$G/guest-3.log" 2>&1
  rc=$?; echo "exit $rc" >> "$G/guest-3.log"
  grep -q 'source identity changed' "$G/guest-3.log" || exit $rc
done
