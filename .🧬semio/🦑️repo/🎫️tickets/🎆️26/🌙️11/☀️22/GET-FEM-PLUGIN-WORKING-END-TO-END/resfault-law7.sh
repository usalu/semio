#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
while [ ! -f "$T/🗑️generated/resfault/l6-done.txt" ]; do sleep 10; done
export CARGO_TARGET_DIR='C:\t\rf' TMP='C:\t\rftmp2' TEMP='C:\t\rftmp2' TMPDIR='C:\t\rftmp2' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
unset CARGO_BUILD_BUILD_DIR
A="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts"
for d in 3d 2d; do
  DIR="$A/🧊️3d"; [ "$d" = 2d ] && DIR="$A/◻️2d"
  (cd "$DIR" && cargo test -j 3 --config 'build.build-dir="C:/t/rf"' --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' -p semio-s-artifact-fem-$d-editor-panels --lib -- results_panel 2>&1) > "$T/🗑️generated/resfault/l7-$d.log" 2>&1
  echo "rc=$?" >> "$T/🗑️generated/resfault/l7-$d.log"
done
echo done > "$T/🗑️generated/resfault/l7-done.txt"
