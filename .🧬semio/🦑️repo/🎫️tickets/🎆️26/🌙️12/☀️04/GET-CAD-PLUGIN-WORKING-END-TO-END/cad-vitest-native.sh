#!/bin/sh
# One CAD TypeScript test file with the installed vitest (no repo binary): sh cad-vitest-native.sh <config> <file> [args], from the repo root.
set -e
root=$(pwd)
dir="$root/✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️packages/🦀️rust/🕸️bindings"
e=$(shasum -a 256 "$dir/semio_session.js" | cut -d' ' -f1)
w=$(shasum -a 256 "$dir/semio_session_bg.wasm" | cut -d' ' -f1)
export SEMIO_CAD_SPATIAL_SESSION="{\"version\":1,\"entry\":\"$dir/semio_session.js\",\"wasm\":\"$dir/semio_session_bg.wasm\",\"entryDigest\":\"$e\",\"wasmDigest\":\"$w\"}"
export NODE_OPTIONS=--max-old-space-size=2048
export SEMIO_CAD_BASE_CONFIG="$1"; shift
exec "$root/node_modules/.bin/vitest" run --config "$root/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/cad-vitest-missing-files.config.ts" --maxWorkers=1 "$@"
