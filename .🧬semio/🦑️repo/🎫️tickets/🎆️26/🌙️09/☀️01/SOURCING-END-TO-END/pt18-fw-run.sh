#!/bin/zsh
cd /Users/ueli/Documents/semio/🧰️framework
env -u RUSTC_WRAPPER RUST_MIN_STACK=134217728 CARGO_TARGET_DIR=/Users/ueli/t/src-pt18 CARGO_BUILD_BUILD_DIR=/Users/ueli/t/src-pt18/b CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 timeout ${PT13_TIMEOUT:-600} cargo "$@"
