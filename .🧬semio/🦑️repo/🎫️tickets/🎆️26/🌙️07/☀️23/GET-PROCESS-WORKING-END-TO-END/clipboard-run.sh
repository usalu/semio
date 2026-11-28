#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; N=$T/🗑️generated/native-tests; G=$T/🗑️generated
export PATH="/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$N/target CARGO_BUILD_BUILD_DIR=$N/build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d" || exit 1
for attempt in 1 2 3 4 5 6 7 8; do
  repo capacity run --memory=${CLIP_MEM:-3600} --cpu=2 -- $HOME/.cargo/bin/cargo test -j 2 --no-fail-fast -p semio-s-artifact-process-process3d-editor --lib "$@" > $G/clipboard-out$attempt.txt 2>&1; rc=$?
  echo "attempt $attempt exit $rc" >> $G/clipboard-attempts.txt
  if grep -q "needs at least\|SIGTERM" $G/clipboard-out$attempt.txt; then sleep 60; else break; fi
done
echo "exit $rc" > $G/clipboard.done
