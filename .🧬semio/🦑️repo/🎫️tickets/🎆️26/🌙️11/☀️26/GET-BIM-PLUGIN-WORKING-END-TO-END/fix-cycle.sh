#!/bin/sh
# usage: fix-cycle.sh SNAPSHOT_ROOT NAME FILE... — seals SNAPSHOT_ROOT again with FILEs (repository paths) from SOURCE (default ~/.frz/bim-1223e) and continues the component from it.
base=${1:?root} name=${2:?name}; shift 2
source=${SOURCE:-$HOME/.frz/bim-1223e}
here=$(cd "$(dirname "$0")" && pwd); overlay="$HOME/.frz/overlay-fix"; rm -rf "$overlay"; mkdir -p "$overlay/tree"
for file in "$@"; do mkdir -p "$overlay/tree/$(dirname "$file")"; cp "$source/$file" "$overlay/tree/$file" || exit 1; printf '%s\n' "$file"; done >"$overlay/list.txt"
FROM="$overlay/tree" LIST="$overlay/list.txt" PATCHES=/dev/null sh "$here/playground-cycle.sh" prepare "$base" 2>&1 | tee "$overlay/prepare.log" | grep '^\[cycle\]'
root=$(sed -n 's/^\[cycle\].* prepared //p' "$overlay/prepare.log" | tail -1); [ -n "$root" ] || { tail -5 "$overlay/prepare.log"; exit 1; }
[ -z "${SEAL_ONLY:-}" ] || { echo "sealed $root"; exit 0; }
MIN_IMAGE_MIB=${MIN_IMAGE_MIB:-3500} CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-3} SEMIO_COMPILER_PARALLELISM=${CARGO_BUILD_JOBS:-3} exec sh "$here/component-local.sh" "$root" "$name"
