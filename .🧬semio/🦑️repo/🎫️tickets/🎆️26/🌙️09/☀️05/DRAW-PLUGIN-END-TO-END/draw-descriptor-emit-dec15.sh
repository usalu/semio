#!/bin/sh
# 🛂️ Emits the Draw component descriptor pair through its own descriptor_is_fresh test, once per run label, under one capacity grant; usage: draw-descriptor-emit-dec15.sh <label> <memory-mb>
R="$(cd "$(dirname "$0")/../../../../../../.." && pwd)"
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
G="$T/🗑️generated"
TC="$(dirname "$(rustup which rustc)")"
cd "$R/🌎️hub" || exit 1
rm -rf "$G/emit-$1"; mkdir -p "$G/emit-$1"
SEMIO_LANGUAGE=en repo capacity run --memory="$2" --cpu=1 --jobs=1 -- env RUSTC=$TC/rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_BUILD_RUSTC=$TC/rustc CARGO_TARGET_DIR=$G/priv-target CARGO_BUILD_BUILD_DIR=$G/priv-build CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 SEMIO_LANGUAGE=en CARGO_TERM_COLOR=never SEMIO_DESCRIBE_EMIT_DIR="$G/emit-$1" $TC/cargo test --no-fail-fast -j 1 -p semio-hub-draw-component --lib descriptor_is_fresh > "$G/emit-$1.txt" 2>&1
echo "exit $?" >> "$G/emit-$1.txt"
