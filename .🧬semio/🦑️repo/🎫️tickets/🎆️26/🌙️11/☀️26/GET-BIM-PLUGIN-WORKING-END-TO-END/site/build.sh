#!/bin/sh
# usage: build.sh LOG COPY_SRC OUT — prints the first error and the summary, exits with the build's own code.
here=$(cd "$(dirname "$0")" && pwd); bun=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
case "$3" in "$HOME"/.frz/*) [ ! -e "$3" ] || { chmod -R u+w "$3"; rm -rf "$3"; } ;; *) echo "[site] the output has to be below ~/.frz"; exit 2 ;; esac
SEMIO_FLEET_FETCH=off nice -n 5 "$bun" "$here/build.mjs" "$2" "$3" >"$1" 2>&1; code=$?
grep -aE '^error|\[site\]|modules transformed|built in' "$1" | cut -c1-600 | head -20
echo "[site] exit $code"; exit $code
