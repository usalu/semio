#!/bin/zsh
# 🚚️ Builds the browser component as <wasm-name>, publishes it and prepares the page, so the page only has to be served. Prints a short digest. Usage: component-to-page.sh <wasm-name>
here=${0:A:h}; log="$here/🗑️generated/$1.log"
[ -n "${SKIP_BUILD:-}" ] || zsh "$here/build-component.sh" "$1"; code=$?; echo "wasm exit $code"
if [ $code -ne 0 ]; then grep 'could not compile' "$log" | sort -u | cut -c1-170; awk '/^error/{n=9} n>0{print; n--}' "$log" | grep -v 'could not compile' | cut -c1-260 | head -70; tail -3 "$log" | cut -c1-300; exit $code; fi
FAST=1 PREPARE_ONLY=1 PUBLISH=1 zsh "$here/lowpoly-serve.sh" 2>&1 | cut -c1-500 | tail -40; echo "prepare exit ${pipestatus[1]}"
