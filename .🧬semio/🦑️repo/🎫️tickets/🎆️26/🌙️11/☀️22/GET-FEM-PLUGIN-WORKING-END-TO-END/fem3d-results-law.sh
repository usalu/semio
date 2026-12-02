#!/usr/bin/env bash
# 🧪️ Runs the FEM 3D overlap law natively in the private dir C:\t\rs3 (target and build dir the same). Usage: fem3d-results-law.sh <filter>
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated/rs3"
export CARGO_TARGET_DIR='C:\t\rs3' CARGO_BUILD_BUILD_DIR='C:\t\rs3' TMP='C:\t\rs3tmp' TEMP='C:\t\rs3tmp' TMPDIR='C:\t\rs3tmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
DIR="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d"
for attempt in $(seq 1 30); do
  (cd "$DIR" && cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'profile.dev.package."*".opt-level=2' --config 'profile.test.package."*".opt-level=2' -p semio-s-artifact-fem-3d-editor --test editor_app_2 -- --nocapture --test-threads 1 "$1") > "$G/law.log" 2>&1
  if grep -aq "^error\(\[\|:\)" "$G/law.log" && ! grep -aq "test result\|panicked" "$G/law.log"; then sleep 180; else break; fi
done
echo "rc=done" >> "$G/law.log"
