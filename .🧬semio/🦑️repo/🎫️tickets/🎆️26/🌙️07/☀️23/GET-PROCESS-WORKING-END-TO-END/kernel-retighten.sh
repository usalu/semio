#!/bin/zsh
# 🧊️ Runs one cargo test invocation with the shared kernel2 target (opt-level 2): kernel-retighten.sh TAG [ENV=V ...] -- cargo-test-args; output in 🗑️generated/rt-TAG.txt.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; G=$T/🗑️generated
export PATH="/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$G/kernel2-target CARGO_BUILD_BUILD_DIR=$G/kernel2-build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off CARGO_PROFILE_DEV_OPT_LEVEL=2
tag=$1; shift; envs=(); while [ "$1" != "--" ]; do envs+=($1); shift; done; shift
cd /Users/ueli/Documents/semio/🧰️framework || exit 1
env $envs $HOME/.cargo/bin/cargo test -j 2 --no-fail-fast "$@" > $G/rt-$tag.txt 2>&1; echo "exit $?" > $G/rt-$tag.done
