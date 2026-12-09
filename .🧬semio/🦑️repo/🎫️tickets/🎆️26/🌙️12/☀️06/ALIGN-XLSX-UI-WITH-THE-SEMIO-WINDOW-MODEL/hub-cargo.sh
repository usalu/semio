#!/bin/zsh
# 🧮️ Runs cargo for any manifest directory (first argument, relative to the repo root) with the shared short target dir, behind the resource guard.
# Usage: hub-cargo.sh <manifest-dir> <cargo-subcommand> [args...]
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL"; O=${HUB_CARGO_OUT:-/Users/ueli/Documents/semio/.cache/b/tmp/xlsx-align}
mkdir -p $O
export PATH=$(echo ~/.rustup/toolchains/nightly-*/bin | awk '{print $1}'):$PATH
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$O/target CARGO_BUILD_BUILD_DIR=$O/build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
cd "/Users/ueli/Documents/semio/$1" || exit 1
SLOTS=2 "$T/resource-guard.sh" repo capacity run --memory=${CAPACITY_MB:-9216} --language=en -- cargo "$2" -j ${JOBS:-4} "${@:3}"
