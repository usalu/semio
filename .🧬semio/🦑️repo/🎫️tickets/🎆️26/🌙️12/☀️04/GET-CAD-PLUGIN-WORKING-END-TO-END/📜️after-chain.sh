#!/bin/sh
cd "$(git rev-parse --show-toplevel)" || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END"
while pgrep -f 'run-cad-rust-chain.sh' >/dev/null; do sleep 20; done
"$T/📜️run-cad-rust-chain2.sh" 21 world
repo cargo --store=shared --configuration=prototype -- check --target wasm32-unknown-unknown --lib -p semio-s-dev-cad > "$T/🗑️generated/guest-21.log" 2>&1; echo "exit $?" >> "$T/🗑️generated/guest-21.log"
