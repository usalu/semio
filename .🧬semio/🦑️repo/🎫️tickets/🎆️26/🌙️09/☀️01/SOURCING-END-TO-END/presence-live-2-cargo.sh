#!/bin/sh
# 🔨️ Native cargo fallback for the live presence run: builds the hub binary (or runs a test) in the wave's shared target dir under a capacity grant. Usage: sh presence-live-2-cargo.sh <log> <memory-mb> <cargo args...>
log=$1; mem=$2; shift 2
exec repo capacity run --memory="$mem" --cpu=2 -- env CARGO_TARGET_DIR=/Users/ueli/t/src-e2e CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 cargo "$@" -j 2 > "$log" 2>&1
