#!/bin/sh
# 🔬️ Compares the component the Rust pass builds for one plugin against the component the TypeScript driver builds for it.
# Usage: components-port-stage-2-digest-compare.sh [plugin-id] (run from the repository root after the ignored Rust E2E wrote $SEMIO_E2E_OUT)
set -eu
plugin="${1:-dag}"
out="${SEMIO_E2E_OUT:?SEMIO_E2E_OUT names the digest file the Rust E2E wrote}"
rust_wasm=$(sed -n 1p "$out"); rust_digest=$(sed -n 2p "$out")
"$HOME/.local/bin/repo" components iterate "$plugin" --mode=prototype
ts_wasm=$(find .cache -name "*.wasm" -newer "$out" -path "*$plugin*" 2>/dev/null | head -1)
ts_digest=$(shasum -a 256 "$ts_wasm" | cut -d' ' -f1)
echo "rust $rust_wasm $rust_digest"
echo "ts   $ts_wasm $ts_digest"
[ "$rust_digest" = "$ts_digest" ] && echo "SAME" || { echo "DIFFERENT"; exit 1; }
