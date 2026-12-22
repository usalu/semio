#!/bin/sh
set -e
root=$(pwd)
dir="$root/✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️packages/🦀️rust/🕸️bindings"
e=$(shasum -a 256 "$dir/semio_session.js" | cut -d' ' -f1)
w=$(shasum -a 256 "$dir/semio_session_bg.wasm" | cut -d' ' -f1)
export SEMIO_CAD_SPATIAL_SESSION="{\"version\":1,\"entry\":\"$dir/semio_session.js\",\"wasm\":\"$dir/semio_session_bg.wasm\",\"entryDigest\":\"$e\",\"wasmDigest\":\"$w\"}"
config="$1"; shift
exec repo tools exec vitest -- run --config "$root/$config" --maxWorkers=1 "$@"
