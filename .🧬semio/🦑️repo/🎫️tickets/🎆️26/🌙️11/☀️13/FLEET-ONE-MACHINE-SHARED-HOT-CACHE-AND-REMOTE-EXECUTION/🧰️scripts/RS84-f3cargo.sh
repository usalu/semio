#!/bin/zsh
# usage: RS84-f3cargo.sh : cargo check of the F3b7b affected crates in the scratch clone (private target/build dir, real rustc, no wrapper)
T=${0:A:h:h}; S=/Users/ueli/semio-wave-sp/1206/RS84/f3b7b-scratch; TC=~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
cd $S || exit 1
export CARGO_TARGET_DIR=/Users/ueli/semio-wave-sp/1206/RS84/f3b7b-target CARGO_BUILD_BUILD_DIR=/Users/ueli/semio-wave-sp/1206/RS84/f3b7b-build CARGO_BUILD_RUSTC=$TC/rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTUP_TOOLCHAIN=nightly-2026-07-20
for c in "$@"; do echo "## cargo check -p $c"; $T/🧰️scripts/proof-slot.sh RS84 $TC/cargo check --offline -p $c --lib 2>&1 | tail -25 | cut -c1-300; done
