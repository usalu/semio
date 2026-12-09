#!/bin/zsh
# 🧮️ Runs cargo for the native WGPU shell-docs crate with a short private target dir.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL"; O=/Users/ueli/Documents/semio/.cache/b/tmp/xlsx-align
mkdir -p $O
export PATH=$(echo ~/.rustup/toolchains/nightly-*/bin | awk '{print $1}'):$PATH
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$O/target CARGO_BUILD_BUILD_DIR=$O/build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
cd "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📄️shell-docs/📦️packages/🦀️rust" || exit 1
SLOTS=2 "$T/resource-guard.sh" cargo "$1" -j 4 "${@:2}"
