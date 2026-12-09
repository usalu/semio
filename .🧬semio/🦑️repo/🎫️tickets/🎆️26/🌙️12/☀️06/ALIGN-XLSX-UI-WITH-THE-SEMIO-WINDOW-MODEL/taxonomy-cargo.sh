#!/bin/zsh
# 🧮️ Runs cargo for any manifest directory (first argument, relative to the repo root) with a taxonomy-only target dir, behind the resource guard (12 GiB disk floor).
# Usage: taxonomy-cargo.sh <manifest-dir> <cargo-subcommand> [args...]
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL"; O=/Users/ueli/Documents/semio/.cache/b/tmp/xlsx-taxonomy
mkdir -p $O
export PATH=$(echo ~/.rustup/toolchains/nightly-*/bin | awk '{print $1}'):$PATH
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$O/target CARGO_BUILD_BUILD_DIR=$O/build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
cd "/Users/ueli/Documents/semio/$1" || exit 1
SLOTS=2 MIN_DISK_GIB=12 "$T/resource-guard.sh" cargo "$2" -j ${JOBS:-4} "${@:3}"
