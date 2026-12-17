#!/bin/bash
# usage: ws38-eng.sh <log name> <engine crate dir under engine> <cargo args...>   (lane m11)
T0="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/FULLY-CONTROLLABLE-FEM-MESHING-AND-FULL-FEATURED-ANALYSIS"
mkdir -p "$T0/🗑️generated/ws38"
out="$1"; C="$2"; shift 2
L="$T0/🗑️generated/ws38/$out.txt"
T='C:\semio\.cache\t\m11'
E="/c/semio/✏️s/🔨️modules/🏗️fem/⚙️engine"
cd "$E" && CARGO_TARGET_DIR="$T" CARGO_BUILD_BUILD_DIR="$T" CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected cargo "$@" --manifest-path "$C/📦️packages/🦀️rust/Cargo.toml" --offline -j 4 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' --message-format short > "$L" 2>&1
echo "exit $?" >> "$L"
