#!/bin/zsh
# 🧊️ One brep kernel cargo invocation (opt-level 2, shared kernel2 target): kernel-one.sh OUT cargo-args... ; run under repo capacity run.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; G=$T/🗑️generated
export PATH="/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$G/kernel2-target CARGO_BUILD_BUILD_DIR=$G/kernel2-build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off CARGO_PROFILE_DEV_OPT_LEVEL=2
cd /Users/ueli/Documents/semio/🧰️framework || exit 1
out=$1; shift
cargo "$@" > $G/$out 2>&1; echo "exit $?" >> $G/$out
