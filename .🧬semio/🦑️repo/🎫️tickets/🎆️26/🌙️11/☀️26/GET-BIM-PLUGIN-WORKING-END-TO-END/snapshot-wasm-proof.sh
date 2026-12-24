#!/bin/sh
# Runs the playground's three renderer engine wasm builds (real source admission, real limits) from a sealed checkout snapshot.
# usage: snapshot-wasm-proof.sh <snapshot-root> <log>
T_SELF="$(cd "$(dirname "$0")" && pwd)/x"
cd "$(dirname "$0")/../../../../../../.." || exit 1
SEMIO_RUN_SOURCE="$(python3 -I -c 'import json,sys,os; r=json.load(open(sys.argv[1]+"/.snapshot.json")); print(json.dumps({"root":sys.argv[1],"origin":os.getcwd(),"digest":r["digest"]}))' "$1")"
export SEMIO_RUN_SOURCE
: > "$2"
ticket="$(cd "$(dirname "$T_SELF")" && pwd)"
repo tools exec --light bun -- "$ticket/snapshot-wasm-proof.ts" "🧰️framework/🔨️modules/🗺️surface" "🧰️framework/🔨️modules/✍️editor" "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph" >> "$2" 2>&1
echo "[proof] exit $? $(date +%T)" >> "$2"
