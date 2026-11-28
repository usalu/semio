#!/bin/sh
# usage: pt16-build.sh <logname> [cargo test args...]
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
L="$1"; shift
cd "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥝️tests-16/📦️packages/🦀️rust" || exit 1
exec env -u RUSTC_WRAPPER RUST_MIN_STACK=134217728 CARGO_TARGET_DIR=/Users/ueli/t/src-pt10 CARGO_BUILD_BUILD_DIR=/Users/ueli/t/src-pt10/b CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 timeout 900 cargo test -j 2 -p semio-plugin-tests-16 "$@" > "$T/🗑️generated/$L" 2>&1
