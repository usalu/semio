#!/bin/zsh
# [DEBUG] direct cargo run of the move/rename tests in the mutations crate, private target dir (the shared repo gate is saturated)
T=${0:A:h}; O=$T/🗑️generated/move-rename; mkdir -p $O/saved
export SEMIO_XLSX_MOVE_SAVE_DIR=$O/saved
export PATH=$(echo ~/.rustup/toolchains/nightly-*/bin):$PATH
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$O/target CARGO_BUILD_BUILD_DIR=$O/build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/📦️packages/🦀️rust" || exit 1
cargo test -j 2 --features testkit "$@" -- move_ moving refus renaming notice sheet_entry reorder
