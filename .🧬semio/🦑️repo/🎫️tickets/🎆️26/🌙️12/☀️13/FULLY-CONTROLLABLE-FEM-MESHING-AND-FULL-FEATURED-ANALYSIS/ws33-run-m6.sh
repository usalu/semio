#!/bin/sh
# usage: ws19-run.sh <workspace-dir> <out> <subcommand> <cargo args...> [-- <test args...>]
ws="$1"; out="$2"; sub="$3"; shift 3
cd "$ws" || exit 1
CARGO_TARGET_DIR='C:\semio\.cache\t\m6' CARGO_BUILD_BUILD_DIR='C:\semio\.cache\t\m6' CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected cargo "$sub" --offline -j 4 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' "$@" > "$out" 2>&1
echo "exit $?" >> "$out"
