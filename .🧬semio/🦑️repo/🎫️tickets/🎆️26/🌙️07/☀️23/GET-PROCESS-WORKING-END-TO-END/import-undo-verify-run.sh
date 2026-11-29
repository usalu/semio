#!/bin/zsh
# usage: import-undo-verify-run.sh TAG — verifies the process descriptor pair, then runs the import/undo laws (run under repo capacity run --memory=5000 --cpu=1 --)
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; G=$T/🗑️generated; TAG=$1
export PATH="/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$G/native-tests/target CARGO_BUILD_BUILD_DIR=$G/native-tests/build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
R=/Users/ueli/Documents/semio
for attempt in 1 2 3 4 5 6; do
  (cd "$R/🌎️hub/🧩️compositions/🏭️process/🧩️component/📦️packages/🦀️rust" && cargo test -j 1 -p semio-hub-process-component descriptor_is_fresh) > $G/iv-$TAG-descriptor.txt 2>&1; rc=$?
  grep -q "signal: 15, SIGTERM" $G/iv-$TAG-descriptor.txt && sleep 30 || break
done
echo "descriptor exit $rc" > $G/iv-$TAG.done
for attempt in 1 2 3 4 5 6; do
  (cd "$R/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d" && cargo test -j 1 --no-fail-fast -p semio-s-artifact-process-process3d-editor --test process3d_interaction_behavior --test process3d_bearbeiten_pane_smoke -- armed_generic exported_json invalid_json picker_accept ordinary_step_and_stl every_user_reachable) > $G/iv-$TAG-laws.txt 2>&1; rc=$?
  grep -q "signal: 15, SIGTERM" $G/iv-$TAG-laws.txt && sleep 30 || break
done
echo "laws exit $rc" >> $G/iv-$TAG.done
