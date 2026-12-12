#!/usr/bin/env bash
# Runs the replica Rust crates' tests on this Windows worker without the repo rustc launcher (own target dir, never on S:).
export CARGO_TARGET_DIR='C:\t\a2t' CARGO_BUILD_BUILD_DIR='C:\t\a2t' TMP='C:\t\a2ttmp' TEMP='C:\t\a2ttmp' CARGO_INCREMENTAL=0 RUSTC_WRAPPER=
mkdir -p /c/t/a2ttmp
cd C:/semio
cargo "$@" --offline -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false'
