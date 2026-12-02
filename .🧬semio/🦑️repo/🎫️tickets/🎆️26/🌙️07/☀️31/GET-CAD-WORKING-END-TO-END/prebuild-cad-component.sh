#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$here/../../../../../../.." && pwd)
g="$here/🗑️generated"
cd "$root"
export WASM_MB=3072 WASM_JOBS=1 RUSTFLAGS="-Zthreads=2" ONLY_HUB=1
if [ "${CAD_PREBUILD_LIBRARY:-1}" = 1 ]; then
  echo "Warming the Hub library separately from the measured component link"
  if ! env -u RUSTC_WRAPPER CARGO_TARGET_DIR=/Users/ueli/t/cad-wasm CARGO_BUILD_BUILD_DIR=/Users/ueli/t/cad-wasm/b CARGO_BUILD_RUSTC=/Users/ueli/t/cad-bin/rustc-bound CARGO_BUILD_RUSTC_WRAPPER= CARGO_INCREMENTAL=0 SEMIO_BUILD_MODE=prototype sh "$here/admit.sh" 1536 1 cargo build -j 1 --config "$here/native-profile.toml" --config "$root/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧵️plain-cargo/⚙️.toml" --profile prototype --manifest-path "🌎️hub/Cargo.toml" -p semio-hub-cad --lib --target wasm32-wasip2 > "$g/native-wasm-hub-genesis-prelink.log" 2>&1; then
    echo "Library-only warmup ended before linking. Trying the measured component build."
    tail -14 "$g/native-wasm-hub-genesis-prelink.log"
  fi
fi
sh "$here/native-wasm-build.sh"
