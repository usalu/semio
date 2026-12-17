#!/bin/bash
# usage: ws43-run.sh <workspace-dir> <log> <subcommand> <cargo args...> [-- <test args...>]   (lane m16, debug unless --release is passed)
W="$1"; L="$2"; S="$3"; shift 3
T='C:\semio\.cache\t\m16'
cd "$W" || exit 1
CARGO_TARGET_DIR="$T" CARGO_BUILD_BUILD_DIR="$T" CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected cargo "$S" --offline -j 4 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' --message-format short "$@" > "$L" 2>&1
echo "exit $?" >> "$L"
