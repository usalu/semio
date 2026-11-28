#!/bin/sh
# 🔬️ Verification build of the stdio binary mutations crate under the plain-cargo front-end bound, with a peak sampler of its rustc.
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$here/../../../../../../.." && pwd)
tgt=/Users/ueli/t/src-warden
(while :; do ps -axo rss,command | grep "[c]rate-name semio_s_artifact_stdio_binary_mutations" | awk '{print $1}' | sort -n | tail -1; sleep 0.5; done) > "$here/🗑️generated/warden-verify-peaks.txt" &
sampler=$!
cd "$root"
env -u RUSTC_WRAPPER CARGO_TARGET_DIR=$tgt CARGO_BUILD_BUILD_DIR=$tgt/b CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_INCREMENTAL=0 SEMIO_BUILD_MODE=prototype \
  cargo build -j 2 --manifest-path 🌎️hub/Cargo.toml -p semio-s-artifact-stdio-binary-mutations --target wasm32-wasip2 --config "$here/native-profile.toml" --config "$root/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧵️plain-cargo/⚙️.toml" --profile prototype > "$here/🗑️generated/warden-verify.log" 2>&1
echo "exit $?" >> "$here/🗑️generated/warden-verify.log"
kill $sampler
