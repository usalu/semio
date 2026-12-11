#!/bin/sh
unset RUSTC_WRAPPER
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR=/Users/ueli/t/cad-test
export CARGO_BUILD_BUILD_DIR=/Users/ueli/t/cad-test-b
unset CARGO_HOME
exec cargo "$@" -j "${CARGO_BUILD_JOBS:-2}"
