#!/bin/sh
cd /Users/ueli/Documents/semio || exit 1
unset RUSTC_WRAPPER
export CARGO_BUILD_RUSTC=/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR=/Users/ueli/t/cad-test-int
for p in semio-plugin-window-kits semio-plugin semio-s-artifact-cad-cad-modes semio-s-artifact-cad-cad-editor semio-s-artifact-puzzle-3d-editor-modes semio-s-artifact-puzzle-5d-puzzle5d semio-s-artifact-bim-model-viewer; do
  echo "=== $p"
  /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/cargo check -j 2 -p $p 2>&1 | tail -40
  echo "=== exit $p: $?"
done
echo "=== tests semio-plugin-window-kits"
/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/cargo check -j 2 -p semio-plugin-window-kits --tests 2>&1 | tail -40
