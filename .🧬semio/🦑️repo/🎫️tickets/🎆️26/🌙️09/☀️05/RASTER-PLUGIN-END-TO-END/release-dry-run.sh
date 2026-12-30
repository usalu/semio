#!/bin/sh
# 🧪️ cargo fetch and metadata, locked and offline, with the lane's registry, for every workspace the release driver touches; argument: tree (default the frozen copy).
I=/Users/ueli/.l/raster/o/3f08/x/p-3e0745ab/m
B=/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
cd "${1:-/Users/ueli/.l/raster/check}" || exit 2
export CARGO_HOME="$I/cargo/home" RUSTC="$B/rustc" RUSTC_WRAPPER=""
failed=0
for manifest in \
  '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/Cargo.toml' \
  '🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️rust/Cargo.toml' \
  '🌎️hub/Cargo.toml'; do
  for step in "fetch --locked --offline" "metadata --locked --offline --format-version 1"; do
    if out=$("$B/cargo" $step --manifest-path "$manifest" 2>&1 >/dev/null); then echo "ok   ${step%% *} $manifest"; else failed=1; echo "FAIL ${step%% *} $manifest"; echo "$out" | head -6; fi
  done
done
exit $failed
