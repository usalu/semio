#!/bin/sh
# 🕸️ Native fallback for the typecheck bindings of `@semio-tech/framework-surface-rs` and `@semio-tech/framework-editor-rs`: the component cdylibs (wasm32-unknown-unknown, prototype) plus the pinned wasm-bindgen --target web --typescript, exactly the two steps of the owner's `wasm` target (`wasm-pack build --target web --no-pack`).
# Usage: sh ts-framework-wasm-native.sh surface|editor
set -eu
unset RUSTC_WRAPPER
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=/Users/ueli/Documents/semio
tgt=/Users/ueli/t/cad-wasm
tools=/Users/ueli/t/cad-wasm-tools
module=$root/🧰️framework/🔨️modules
case "$1" in
  surface) component=$module/🗺️surface/🧩️component/📦️packages/🦀️rust; out=$module/🗺️surface/📦️packages/🦀️rust/🕸️bindings; crate=semio_framework_surface_component; name=framework_surface ;;
  editor) component=$module/✍️editor/🧩️component/📦️packages/🦀️rust; out=$module/✍️editor/📦️packages/🦀️rust/pkg; crate=semio_framework_editor_component; name=framework_editor ;;
esac
cd "$root"
CARGO_TARGET_DIR=$tgt CARGO_BUILD_BUILD_DIR=$tgt/b SEMIO_BUILD_MODE=prototype sh "$here/admit.sh" 3500 2 cargo build -j 2 --config "$here/native-profile.toml" --config "$root/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧵️plain-cargo/⚙️.toml" --profile prototype --target wasm32-unknown-unknown --manifest-path "$component/Cargo.toml" --lib
mkdir -p "$out"
"$tools/bin/wasm-bindgen" --target web --typescript --out-dir "$out" --out-name "$name" "$tgt/wasm32-unknown-unknown/prototype/$crate.wasm"
ls -la "$out"
