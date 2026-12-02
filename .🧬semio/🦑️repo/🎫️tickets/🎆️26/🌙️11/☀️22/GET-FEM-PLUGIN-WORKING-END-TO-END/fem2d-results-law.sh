#!/usr/bin/env bash
# 🧪️ Runs one FEM 2D/3D results-cluster law natively in the private dir C:\t\rs2 (same flags as the redo O2 lane). Usage: fem2d-results-law.sh <2d|3d> <filter>
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated/rs2"; mkdir -p "$G" /c/t/rs2tmp
export CARGO_TARGET_DIR='C:\t\rs2' CARGO_BUILD_BUILD_DIR='C:\t\rs2' TMP='C:\t\rs2tmp' TEMP='C:\t\rs2tmp' TMPDIR='C:\t\rs2tmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
A="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts"
if [ "$1" = 2d ]; then DIR="$A/◻️2d"; PKG=semio-s-artifact-fem-2d-editor; else DIR="$A/🧊️3d"; PKG=semio-s-artifact-fem-3d-editor; fi
(cd "$DIR" && cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'profile.dev.package."*".opt-level=2' --config 'profile.test.package."*".opt-level=2' -p "$PKG" --test editor_app_2 -- --nocapture --test-threads 1 "$2") > "$G/law-$1.log" 2>&1
echo "rc=$?" >> "$G/law-$1.log"
