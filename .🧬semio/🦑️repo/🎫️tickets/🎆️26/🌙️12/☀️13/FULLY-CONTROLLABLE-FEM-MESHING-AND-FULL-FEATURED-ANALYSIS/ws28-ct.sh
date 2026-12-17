#!/bin/sh
# usage: ws28-ct.sh <3d|eng> <outname> <cargo test args...>   (lane m3 for 3d, m4 for engine)
lane="$1"; out="$2"; shift; shift
G="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/FULLY-CONTROLLABLE-FEM-MESHING-AND-FULL-FEATURED-ANALYSIS/🗑️generated/ws28"
if [ "$lane" = "eng" ]; then T='C:\semio\.cache\t\m4'; D="/c/semio/✏️s/🔨️modules/🏗️fem/⚙️engine"; else T='C:\semio\.cache\t\m3'; D="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d"; fi
cd "$D" || exit 1
CARGO_TARGET_DIR="$T" CARGO_BUILD_BUILD_DIR="$T" CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected cargo "${CARGO_CMD:-test}" --offline -j 4 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' --message-format short "$@" > "$G/$out.txt" 2>&1
echo "exit $?" >> "$G/$out.txt"
