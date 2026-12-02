#!/bin/zsh
# usage: V=<tag> utility-state-cargo.sh <dir-relative-to-repo> <cargo test args...>
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; N=$T/🗑️generated/native-tests; G=$T/🗑️generated
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$N/target CARGO_BUILD_BUILD_DIR=$N/build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
export PATH="/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH"
D=$1; shift
cd "/Users/ueli/Documents/semio/$D" || exit 1
repo capacity run --memory=4096 --cpu=2 -- $HOME/.cargo/bin/cargo test -j 1 --no-fail-fast "$@" > $G/us-$V.txt 2>&1
echo "exit=$?" >> $G/us-$V.txt
