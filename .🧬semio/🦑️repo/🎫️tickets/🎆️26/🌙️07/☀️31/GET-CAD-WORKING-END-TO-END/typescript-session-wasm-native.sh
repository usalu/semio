#!/bin/sh
# Native fallback for @semio-tech/s-spatial-kernel-semio-session-rs:wasm: cargo cdylib (wasm32-unknown-unknown) + pinned wasm-bindgen --target web into 🕸️bindings.
set -eu
unset RUSTC_WRAPPER
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
root=/Users/ueli/Documents/semio
tgt=${CAD_WASM_SESSION_TARGET:-/Users/ueli/t/cad-wasm}
ver=$(awk '/^name = "wasm-bindgen"$/{getline; gsub(/[^0-9.]/,"",$0); print; exit}' "$root/Cargo.lock")
tools=/Users/ueli/t/cad-wasm-tools
if [ ! -x "$tools/bin/wasm-bindgen" ]; then
  CARGO_TARGET_DIR=$tgt/tools cargo install wasm-bindgen-cli --version "$ver" --locked --root "$tools" -j 2
fi
cd "$root"
CARGO_TARGET_DIR=$tgt CARGO_BUILD_BUILD_DIR=$tgt/b SEMIO_BUILD_MODE=prototype cargo build -j ${CAD_WASM_JOBS:-2} --config "$(dirname "$0")/native-profile.toml" --config "$root/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧵️plain-cargo/⚙️.toml" --profile prototype --target wasm32-unknown-unknown --manifest-path "✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧩️component/📦️packages/🦀️rust/Cargo.toml"
out="$root/✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️packages/🦀️rust/🕸️bindings"
mkdir -p "$out"
"$tools/bin/wasm-bindgen" --target web --out-dir "$out" --out-name semio_session "$tgt/wasm32-unknown-unknown/prototype/semio_s_spatial_kernel_semio_session_component.wasm"
ls -la "$out"
