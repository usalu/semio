#!/bin/sh
# Native wasm cargo check of the slabs component, isolated target dir.
set -eu
T=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd); root=$(CDPATH= cd -- "$T/../../../../../../.." && pwd)
tgt=/Users/ueli/t/src-depth
cd "$root" && env -u RUSTC_WRAPPER CARGO_TARGET_DIR=$tgt CARGO_BUILD_BUILD_DIR=$tgt/b CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_INCREMENTAL=0 SEMIO_BUILD_MODE=prototype \
 cargo build -j 3 --target wasm32-wasip2 --config "$T/native-profile.toml" --config "$root/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧵️plain-cargo/⚙️.toml" --profile prototype --manifest-path "${MANIFEST:-✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🧱️slabs/Cargo.toml}" -p "${PKG:-semio-s-plugin-sourcing-slabs-component}" --lib
