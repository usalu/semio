#!/bin/sh
# 🚦️ Lane B queue: after the extension builds, the typescript agent's session and cad geometry wasm cargo steps, then the dev cad browser wasm, one cargo at a time.
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd); cd "$here"
while kill -0 "$1" 2>/dev/null; do sleep 5; done
export CAD_WASM_SESSION_TARGET=/Users/ueli/t/cad-wasm
sh ./typescript-session-wasm-native.sh > 🗑️generated/laneb-session.log 2>&1; echo "session exit $?" >> 🗑️generated/laneb-queue.out
sh ./typescript-cad-geometry-wasm-native.sh > 🗑️generated/laneb-geometry.log 2>&1; echo "geometry exit $?" >> 🗑️generated/laneb-queue.out
(cd "../../../../../../../✏️s/🧑‍💻dev/📐️cad/📦️packages/🦀️rust" && repo "../../🏗️build/📜️script.ts" wasm) > 🗑️generated/laneb-cadwasm.log 2>&1; echo "cadwasm exit $?" >> 🗑️generated/laneb-queue.out
