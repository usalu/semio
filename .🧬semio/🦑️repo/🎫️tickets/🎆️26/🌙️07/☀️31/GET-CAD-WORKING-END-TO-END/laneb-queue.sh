#!/bin/sh
# 🚦️ Lane B queue: the typescript agent's session wasm and cad geometry wasm cargo steps (absolute script paths so the profile config resolves), one cargo at a time, -j 5.
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd); cd "$here"
export CAD_WASM_SESSION_TARGET=/Users/ueli/t/cad-wasm CAD_WASM_JOBS=5
: > 🗑️generated/laneb-queue.out
sh "$here/typescript-session-wasm-native.sh" > 🗑️generated/laneb-session.log 2>&1; echo "session exit $?" >> 🗑️generated/laneb-queue.out
sh "$here/typescript-cad-geometry-wasm-native.sh" > 🗑️generated/laneb-geometry.log 2>&1; echo "geometry exit $?" >> 🗑️generated/laneb-queue.out
