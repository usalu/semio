#!/bin/sh
set -eu
workspace=/Users/ueli/Documents/semio
ticket="$workspace/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-END-TO-END"
warm="$workspace/.🧬semio/🦑️repo/🎫️tickets/🎆26/🌙09/☀️22/WFC-END-TO-END/🗑️generated"
toolchain=/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin
repo=/Users/ueli/.local/share/semio/repo/g/9cbd239f40743fea3043336f2a87ff76ee46f4041dde9b994c18244ecf730b30/repo
case "${1-}" in
  bitmap)
    manifest="$workspace/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml"
    filter=a_mounted_keep_preview_authors_one_complete_pin_edit
    log="$ticket/🗑️generated/bitmap-mounted-keep-preview-r9.log"
    ;;
  folder)
    manifest="$workspace/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📦️packages/🦀️rust/Cargo.toml"
    filter=native_folder_reads_the_shared_browser_archive_frame_and_latest_pair
    log="$ticket/🗑️generated/native-folder-golden-native.log"
    export TMPDIR="$ticket/🗑️generated" TMP="$ticket/🗑️generated" TEMP="$ticket/🗑️generated"
    ;;
  *) printf "usage: %s bitmap|folder\n" "$0" >&2; exit 2 ;;
esac
cd "$workspace"
export CARGO_TARGET_DIR="$warm/target" CARGO_BUILD_BUILD_DIR="$warm/build"
export RUSTC="$toolchain/bin/rustc" RUSTC_WRAPPER= RUSTC_WORKSPACE_WRAPPER=
export CARGO_BUILD_JOBS=1 RUST_MIN_STACK=33554432 SEMIO_REPO_SELF_REINSTALL=off LANG=en_US.UTF-8
exec "$repo" capacity run --memory=1792 -- "$toolchain/bin/cargo" test --offline --locked --manifest-path "$manifest" --lib "$filter" -- --test-threads=1 >"$log" 2>&1
