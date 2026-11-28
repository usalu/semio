#!/bin/sh
# 🔁️ The build and stage half of `rebuild-sourcing-retry.sh` for the hub sourcing component, without its tail: it neither kills nor restarts a server and runs no journey, so 6081 stays untouched; a private server on another port serves the staged module.
# Usage: NATIVE=1 sh viewer-fixes-wasm.sh [attempts]   (from the workspace root)
# The wasm build is a -j 2 copy of native-wasm-build.sh (the memory rule; -j 4 let the host warden terminate the viewer-app and editor-app units).
# @see ./rebuild-sourcing-retry.sh
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
package=semio-hub-sourcing-component; base=semio_hub_sourcing_component; i=0; start=$(date +%s)
until [ -f "$here/🗑️generated/native-wasm/$base.wasm" ] && [ "$(stat -f %m "$here/🗑️generated/native-wasm/$base.wasm")" -gt "$start" ]; do
  [ $i -ge "${1:-2}" ] && { echo "gave up $package"; exit 1; }
  until mkdir "$here/🗑️generated/build.lock" 2>/dev/null; do sleep 30; done
  NATIVE="${NATIVE:-}" ONLY="$package" ONLY_HUB=1 sh "$here/viewer-fixes-wasm-build.sh" > "$here/🗑️generated/vf-wasm-$i.txt" 2>&1
  rmdir "$here/🗑️generated/build.lock"; echo "$package attempt $i done"; i=$((i+1))
  [ -f "$here/🗑️generated/native-wasm/$base.wasm" ] && [ "$(stat -f %m "$here/🗑️generated/native-wasm/$base.wasm")" -gt "$start" ] || sleep 120
done
BUN=$(ls -d ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
SEMIO_NATIVE_TRANSPILE_BIN=${SEMIO_NATIVE_TRANSPILE_BIN:-$PWD/.cache/b/p/m/browser/prototype/tools/native-transpile/darwin/semio-native-transpile} "$BUN" "$here/native-stage-modules.ts" sourcing
