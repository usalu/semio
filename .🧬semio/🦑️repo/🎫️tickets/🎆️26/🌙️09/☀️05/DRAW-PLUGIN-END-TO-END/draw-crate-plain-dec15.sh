#!/bin/sh
# 🧪️ Plain-rustc native cargo under an explicit capacity grant with private target dirs for the Draw hub crates; usage: draw-crate-plain-dec15.sh <check|test> <memory-mb> [extra cargo args]
R="$(cd "$(dirname "$0")/../../../../../../.." && pwd)"
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
G="$T/🗑️generated"
TC="$(dirname "$(rustup which rustc)")"
cd "$R/🌎️hub" || exit 1
mode="$1"; mem="$2"; shift 2
case "$mode" in check) a="check -p semio-hub-draw -p semio-hub-draw-component --tests";; test) a="test --no-fail-fast -p semio-hub-draw -p semio-hub-draw-component";; esac
SEMIO_LANGUAGE=en repo capacity run --memory="$mem" --cpu=1 --jobs=1 -- env RUSTC=$TC/rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_BUILD_RUSTC=$TC/rustc CARGO_TARGET_DIR=$G/priv-target CARGO_BUILD_BUILD_DIR=$G/priv-build CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 SEMIO_LANGUAGE=en $TC/cargo $a -j 1 "$@" > "$G/plain-$mode.txt" 2>&1
echo "exit $?" >> "$G/plain-$mode.txt"
