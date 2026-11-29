#!/bin/zsh
# usage: kernel2-run.sh TAG cargo-test-args...   (env: KB1_ONLY KB1_LIMIT KB1_THREADS passthrough, K2_MEM)
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; G=$T/🗑️generated
TAG=$1; shift
export PATH="/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$G/kernel2-target CARGO_BUILD_BUILD_DIR=$G/kernel2-build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off CARGO_PROFILE_DEV_OPT_LEVEL=2
cd /Users/ueli/Documents/semio/🧰️framework || exit 1
for attempt in 1 2 3 4 5 6; do
  repo capacity run --memory=${K2_MEM:-4500} --cpu=2 -- $HOME/.cargo/bin/cargo test -j 2 --no-fail-fast -p semio-framework-3d-brep-boolean --lib "$@" > $G/k2-$TAG-out.txt 2>&1; rc=$?
  echo "attempt $attempt exit $rc" >> $G/k2-$TAG-attempts.txt
  if grep -q "signal: 15, SIGTERM" $G/k2-$TAG-out.txt; then sleep 30; else break; fi
done
echo "exit $rc" > $G/k2-$TAG.done
