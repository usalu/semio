#!/bin/zsh
# usage: WS=workspace-rel oversize-export-run.sh TAG cargo-test-args...   (runs in the process3d workspace)
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; G=$T/🗑️generated; N=$G/native-tests
TAG=$1; shift
export PATH="/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$N/target CARGO_BUILD_BUILD_DIR=$N/build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
cd "/Users/ueli/Documents/semio/${WS:-✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d}" || exit 1
for attempt in $(seq 1 30); do
  repo capacity run --memory=${VR_MEMORY:-4096} --cpu=2 -- $HOME/.cargo/bin/cargo test -j 1 --no-fail-fast "$@" > $G/oe-$TAG-out.txt 2>&1; rc=$?; cp $G/oe-$TAG-out.txt $G/oe-$TAG-out-$attempt.txt
  echo "attempt $attempt exit $rc" >> $G/oe-$TAG-attempts.txt
  if grep -q "signal: 15, SIGTERM\|waiting longer cannot help" $G/oe-$TAG-out.txt; then sleep 30; else break; fi
done
echo "exit $rc" > $G/oe-$TAG.done
