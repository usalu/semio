#!/bin/zsh
cd /Users/ueli/Documents/semio
env -u RUSTC_WRAPPER RUST_MIN_STACK=134217728 CARGO_TARGET_DIR=/Users/ueli/t/src-pt13 CARGO_BUILD_BUILD_DIR=/Users/ueli/t/src-pt13/b CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 timeout ${PT13_TIMEOUT:-600} cargo "$@"
