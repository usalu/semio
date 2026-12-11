#!/bin/sh
export CARGO_TARGET_DIR='G:\t\rsd' CARGO_BUILD_BUILD_DIR='G:\t\rsd' CARGO_UNSTABLE_BUILD_DIR_NEW_LAYOUT=false CARGO_UNSTABLE_FINE_GRAIN_LOCKING=false TMP='G:\t\tmprs' TEMP='G:\t\tmprs' TMPDIR='G:\t\tmprs' CARGO_INCREMENTAL=0 RUSTFLAGS=-Zshare-generics=n CARGO_PROFILE_DEV_DEBUG=0 RUST_MIN_STACK=268435456
mkdir -p /g/t/tmprs /g/t/logs-rs
exec cargo "$@"
