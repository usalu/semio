#!/bin/sh
# usage: ws32-wasm-check.sh <outname> <cargo args...>   (workspace root C:\semio, lane m5 subdir wasm, -j 4)
out="$1"; shift
T0="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/FULLY-CONTROLLABLE-FEM-MESHING-AND-FULL-FEATURED-ANALYSIS"
T='C:\semio\.cache\t\m5\w'
cd /c/semio || exit 1
CARGO_TARGET_DIR="$T" CARGO_BUILD_BUILD_DIR="$T" CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected cargo "$@" --offline -j 4 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' --message-format short > "$T0/🗑️generated/$out.txt" 2>&1
echo "exit $?" >> "$T0/🗑️generated/$out.txt"
