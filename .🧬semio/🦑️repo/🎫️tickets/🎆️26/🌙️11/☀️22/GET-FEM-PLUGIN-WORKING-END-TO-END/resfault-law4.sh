#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; mkdir -p "$T/🗑️generated/resfault"
export CARGO_TARGET_DIR='C:\t\rf' TMP='C:\t\rftmp2' TEMP='C:\t\rftmp2' TMPDIR='C:\t\rftmp2' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
unset CARGO_BUILD_BUILD_DIR
A="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts"
for d in 3d 2d; do
  if [ "$d" = 2d ]; then DIR="$A/◻️2d"; PKG=semio-s-artifact-fem-2d-editor; else DIR="$A/🧊️3d"; PKG=semio-s-artifact-fem-3d-editor; fi
  LOG="$T/🗑️generated/resfault/l4-$d.log"
  (cd "$DIR" && cargo test -j 3 --config 'build.build-dir="C:/t/rf"' --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' -p "$PKG" --test editor_app --test editor_app_2 -- the_space_chord oversized playback result_display mode_index results_panel chosen_mode 2>&1) > "$LOG" 2>&1
  echo "rc=$?" >> "$LOG"
done
echo done > "$T/🗑️generated/resfault/l4-done.txt"
