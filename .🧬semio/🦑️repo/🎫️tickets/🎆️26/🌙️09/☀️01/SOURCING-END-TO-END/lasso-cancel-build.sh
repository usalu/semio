#!/bin/sh
# 🔨️ Rebuilds the hub sourcing component under the build lock (retrying on peers' half-edited crates), stages it, and copies its descriptor into the committed hub component folder. Never restarts or kills a host.
# Usage: sh lasso-cancel-build.sh   (from the workspace root)
# @see ./rebuild-sourcing-retry.sh
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
rm -rf "$here/🗑️generated/native-wasm/semio_hub_sourcing_component.wasm"
pkg=semio-hub-sourcing-component; base=semio_hub_sourcing_component; start=$(date +%s); i=0
until [ -f "$here/🗑️generated/native-wasm/$base.wasm" ] && [ "$(stat -f %m "$here/🗑️generated/native-wasm/$base.wasm")" -gt "$start" ]; do
  [ $i -ge 4 ] && { echo "gave up $pkg"; exit 1; }
  until mkdir "$here/🗑️generated/build.lock" 2>/dev/null; do sleep 30; done
  while [ "$(pgrep -f "cargo (build|test|check)" | wc -l)" -ge 2 ]; do sleep 30; done; NATIVE=1 ONLY="$pkg" ONLY_HUB=1 sh "$here/lasso-wasm-build.sh" > "$here/🗑️generated/lasso-build-$i.txt" 2>&1
  rmdir "$here/🗑️generated/build.lock"; echo "attempt $i done"; i=$((i+1))
  [ -f "$here/🗑️generated/native-wasm/$base.wasm" ] && [ "$(stat -f %m "$here/🗑️generated/native-wasm/$base.wasm")" -gt "$start" ] || sleep 120
done
BUN=$(ls -d ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
SEMIO_NATIVE_TRANSPILE_BIN=${SEMIO_NATIVE_TRANSPILE_BIN:-$PWD/.cache/b/p/m/browser/prototype/tools/native-transpile/darwin/semio-native-transpile} "$BUN" "$here/native-stage-modules.ts" sourcing || exit 1
M="$PWD/.cache/b/p/m/browser/prototype/modules/🪵️sourcing"; D="$PWD/🌎️hub/🧩️compositions/🪵️sourcing/🧩️component"
cmp -s "$D/🛂️.descriptor.semio" "$M/🛂️.descriptor.semio" || { cp "$M/🛂️.descriptor.semio" "$M/🔣️.json" "$D/"; echo "refreshed $D"; }
echo build-done
