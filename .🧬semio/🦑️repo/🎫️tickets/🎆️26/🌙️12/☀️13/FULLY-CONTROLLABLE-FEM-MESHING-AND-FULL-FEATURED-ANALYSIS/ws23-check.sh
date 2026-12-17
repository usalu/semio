#!/bin/sh
# usage: ws23-check.sh <outname> <cargo check args...>   (lane m3, -j 4, 3D plugin workspace)
out="$1"; shift
cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d" || exit 1
G="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/FULLY-CONTROLLABLE-FEM-MESHING-AND-FULL-FEATURED-ANALYSIS/🗑️generated/ws23"
CARGO_TARGET_DIR='C:\semio\.cache\t\m3' CARGO_BUILD_BUILD_DIR='C:\semio\.cache\t\m3' CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected cargo check --offline -j 4 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' --message-format short "$@" > "$G/$out.txt" 2>&1
echo "exit $?" >> "$G/$out.txt"
