#!/bin/sh
# usage: ws37-ct.sh <outname> <package> <cargo args...>
out="$1"; pkg="$2"; shift; shift
T0="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/FULLY-CONTROLLABLE-FEM-MESHING-AND-FULL-FEATURED-ANALYSIS"
T='C:\semio\.cache\t\m10'
mkdir -p "$T0/🗑️generated/ws37"
cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d" || exit 1
CARGO_TARGET_DIR="$T" CARGO_BUILD_BUILD_DIR="$T" CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected cargo "${CARGO_CMD:-test}" -p "$pkg" --offline -j 4 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' --message-format short "$@" > "$T0/🗑️generated/ws37/$out.txt" 2>&1
echo "exit $?" >> "$T0/🗑️generated/ws37/$out.txt"
