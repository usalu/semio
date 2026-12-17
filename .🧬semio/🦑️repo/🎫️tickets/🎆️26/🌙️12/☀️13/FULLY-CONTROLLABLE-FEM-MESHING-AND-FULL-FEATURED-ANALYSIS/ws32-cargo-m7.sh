#!/bin/bash
# usage: ws32-cargo-m7.sh <log> <manifest path under 🧰️framework> <cargo args...>
L="$1"; M="$2"; shift 2
T='C:\semio\.cache\t\m7'
E="/c/semio/🧰️framework"
cd "$E" && CARGO_TARGET_DIR="$T" CARGO_BUILD_BUILD_DIR="$T" CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected cargo "$@" --manifest-path "$M" --offline -j 4 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' --message-format short > "$L" 2>&1
echo "exit $?" >> "$L"
