#!/bin/bash
# usage: c.sh <2|3> <log> <cargo args...>   (cargo test by default when first arg is not check)
D="$1"; L="$2"; shift 2
if [ "$D" = "F" ]; then W="/c/semio/✏️s/🔌️plugins/🏗️fem"; T='C:\semio\.cache\t\m2'; elif [ "$D" = "2" ]; then W="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d"; T='C:\semio\.cache\t\m2'; else W="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d"; T='C:\semio\.cache\t\m3'; fi
cd "$W" && CARGO_TARGET_DIR="$T" CARGO_BUILD_BUILD_DIR="$T" CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected cargo "$@" --offline -j 4 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' --message-format short > "$L" 2>&1
echo "exit $?" >> "$L"
