#!/bin/zsh
# 🧪️ Runs the wfc graph window laws natively under one capacity grant.
# Usage: repo capacity run --memory=5000 --cpu=2 -- graph-window-wfc-check.sh
cd /Users/ueli/Documents/semio
lane="$PWD/.cache/b/r/m/u/l/pgraph"; toolchain="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
export SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk
export CARGO_HOME="$PWD/.cache/b/r/m/cargo/home" CARGO_BUILD_BUILD_DIR="$lane" CARGO_TARGET_DIR="$lane/t-ce555540" RUSTC="$toolchain/rustc" RUSTC_WRAPPER= CARGO_INCREMENTAL=0
for pair in "◻️2d:semio-s-artifact-wfc-2d" "🧊️3d:semio-s-artifact-wfc-3d-wfc3d"; do
  nice -n 19 "$toolchain/cargo" test --offline --locked --lib --jobs 2 --manifest-path "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/${pair%%:*}/Cargo.toml" -p "${pair##*:}" the_canvas_is_told 2>&1 | grep -E "^error|^test |^test result|-->" | head -40
done
