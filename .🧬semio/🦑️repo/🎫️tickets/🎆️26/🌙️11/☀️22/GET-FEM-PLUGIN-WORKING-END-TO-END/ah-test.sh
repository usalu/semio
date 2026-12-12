#!/usr/bin/env bash
# 🧪 Native archive-load cost law of the fem3d editor on lane C:\t\ah (-j 2): ah-test.sh <label> [extra cargo test filter args]
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated/ah"; mkdir -p "$G" /c/t/ahtmp
cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d" || exit 2
export TMP='C:\t\ahtmp' TEMP='C:\t\ahtmp' TMPDIR='C:\t\ahtmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR='C:\t\ah' CARGO_BUILD_BUILD_DIR='C:\t\ah' RUSTC_WRAPPER= RUST_MIN_STACK=134217728
cargo test -j 2 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config unstable.build-dir-new-layout=false --config 'profile.dev.package."*".opt-level=2' --config 'profile.test.package."*".opt-level=2' -p semio-s-artifact-fem-3d-editor --test editor_live_cleanup -- --nocapture --test-threads=1 archive_replacement > "$G/$1.log" 2>&1
echo "rc=$?" >> "$G/$1.log"
