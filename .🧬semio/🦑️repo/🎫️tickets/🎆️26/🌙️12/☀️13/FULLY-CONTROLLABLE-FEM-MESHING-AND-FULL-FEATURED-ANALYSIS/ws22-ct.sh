#!/bin/sh
# usage: ws22-ct.sh <3d|2d> <outname> <cargo test args...>
lane="$1"; out="$2"; shift; shift
if [ "$lane" = "2d" ]; then T='C:\semio\.cache\t\m2'; D="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d"; else T="C:\\semio\\.cache\\t\\${WS22_LANE:-m3}"; D="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d"; fi
cd "$D" || exit 1
G="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/FULLY-CONTROLLABLE-FEM-MESHING-AND-FULL-FEATURED-ANALYSIS/🗑️generated/ws22"
CARGO_TARGET_DIR="$T" CARGO_BUILD_BUILD_DIR="$T" CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected cargo "${CARGO_CMD:-test}" --offline -j 4 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' --message-format short "$@" > "$G/$out.txt" 2>&1
echo "exit $?" >> "$G/$out.txt"
