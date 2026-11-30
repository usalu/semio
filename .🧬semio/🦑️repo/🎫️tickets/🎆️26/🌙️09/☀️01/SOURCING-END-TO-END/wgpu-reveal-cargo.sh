#!/bin/sh
# 🧪 Native cargo runs of the wgpu reveal-delay laws (own target dir, -j 2): usage `wgpu-reveal-cargo.sh <label> <crate dir> <cargo args...>`.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"; OUT="$T/🗑️generated"; mkdir -p "$OUT"
export CARGO_TARGET_DIR=/Users/ueli/t/src-wgpu CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
LABEL="$1"; DIR="$2"; shift 2
cd "$DIR" || exit 1
cargo "$@" > "$OUT/wgpu-reveal-$LABEL.log" 2>&1
echo "exit $?" >> "$OUT/wgpu-reveal-$LABEL.log"
