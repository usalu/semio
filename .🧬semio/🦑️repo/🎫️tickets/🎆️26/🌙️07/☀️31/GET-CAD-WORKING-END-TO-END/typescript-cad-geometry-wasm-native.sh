#!/bin/sh
# Native fallback for the cad geometry browser wasm (s-cad-geometry-browser): cargo cdylib (wasm32-unknown-unknown, prototype profile) + pinned wasm-bindgen --target web into 🕸️bindings.
set -eu
unset RUSTC_WRAPPER
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
root=/Users/ueli/Documents/semio
tgt=${CAD_WASM_SESSION_TARGET:-/Users/ueli/t/cad-wasm-session}
tools=/Users/ueli/t/cad-wasm-tools
cd "$root"
CARGO_TARGET_DIR=$tgt CARGO_BUILD_BUILD_DIR=$tgt/b SEMIO_BUILD_MODE=prototype sh "$(dirname "$0")/admit.sh" 5120 2 cargo build -j ${CAD_WASM_JOBS:-1} --config "$(dirname "$0")/native-profile.toml" --config "$root/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧵️plain-cargo/⚙️.toml" --profile prototype --target wasm32-unknown-unknown --manifest-path "✏️s/🧑‍💻dev/📐️cad/📦️packages/🦀️rust/Cargo.toml" --lib
out="$root/✏️s/🧑‍💻dev/📐️cad/📦️packages/🦀️rust/🕸️bindings"
mkdir -p "$out"
"$tools/bin/wasm-bindgen" --target web --out-dir "$out" --out-name cad_geometry "$tgt/wasm32-unknown-unknown/prototype/semio_s_dev_cad.wasm"
ls -la "$out"
