#!/usr/bin/env bash
cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d" || exit 2
export TMP='C:\t\retmp' TEMP='C:\t\retmp' TMPDIR='C:\t\retmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR='C:\t\re' RUST_MIN_STACK=134217728 RUSTC_WRAPPER=
cargo test -j 3 --config 'build.build-dir="C:/t/re"' --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' -p semio-s-artifact-fem-2d-editor --test "$1" --no-fail-fast --message-format short -- "${@:2}"
echo "rc=$?"
