#!/bin/zsh
# usage: editor-failures-b-run.sh TAG WORKSPACE_REL cargo-test-args...
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; N=$T/🗑️generated/native-tests; G=$T/🗑️generated
TAG=$1; WS=$2; shift 2
export PATH="/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$N/target CARGO_BUILD_BUILD_DIR=$N/build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
cd "/Users/ueli/Documents/semio/$WS" || exit 1
for attempt in 1 2 3 4 5 6; do
  cargo test -j 1 --no-fail-fast "$@" > $G/fb-$TAG-out.txt 2>&1; rc=$?
  echo "attempt $attempt exit $rc" >> $G/fb-$TAG-attempts.txt
  if grep -q "signal: 15, SIGTERM" $G/fb-$TAG-out.txt; then sleep 30; else break; fi
done
echo "exit $rc" > $G/fb-$TAG.done
