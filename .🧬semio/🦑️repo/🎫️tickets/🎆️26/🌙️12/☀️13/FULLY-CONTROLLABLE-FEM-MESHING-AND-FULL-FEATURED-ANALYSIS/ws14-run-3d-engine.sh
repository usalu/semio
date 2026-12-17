#!/bin/sh
# usage: c2d.sh <crate> <out> [test filter...]
crate="$1"; out="$2"; shift 2
cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d" || exit 1
CARGO_TARGET_DIR='C:\semio\.cache\t\mt' CARGO_BUILD_BUILD_DIR='C:\semio\.cache\t\mt' CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected cargo test --offline -j 4 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' -p "$crate" "$@" > "$out" 2>&1
echo "exit $?" >> "$out"
