#!/bin/sh
here="$(cd "$(dirname "$0")" && pwd)"
G="$here/🗑️generated/ws30"; mkdir -p "$G"
T='C:\semio\.cache\t\m3'
cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d" || exit 1
CARGO_TARGET_DIR="$T" CARGO_BUILD_BUILD_DIR="$T" CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected cargo test --offline -j 4 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' --message-format short -p semio-s-artifact-fem-3d-editor-session --release --lib fem3d_production_numerical_child_solves_house -- --nocapture --test-threads=1 > "$G/native-house.txt" 2>&1
echo "exit $?" >> "$G/native-house.txt"
