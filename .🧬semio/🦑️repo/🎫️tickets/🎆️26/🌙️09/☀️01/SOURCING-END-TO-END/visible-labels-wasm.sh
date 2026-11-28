#!/bin/sh
# 🧱 One lock-guarded native hub wasm build plus module staging for the visible-labels ticket; never restarts the serve.
R=/Users/ueli/Documents/semio; T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"; cd "$R" || exit 1
until mkdir "$T/🗑️generated/build.lock" 2>/dev/null; do sleep 30; done
NATIVE=1 ONLY=semio-hub-sourcing-component ONLY_HUB=1 sh "$T/native-wasm-build.sh" > "$T/🗑️generated/visible-labels-wasm-build.txt" 2>&1; rmdir "$T/🗑️generated/build.lock"
BUN=$(ls -d ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
SEMIO_NATIVE_TRANSPILE_BIN=$PWD/.cache/b/p/m/browser/prototype/tools/native-transpile/darwin/semio-native-transpile "$BUN" "$T/native-stage-modules.ts" sourcing sourcing-module-beams sourcing-module-slabs sourcing-module-windows > "$T/🗑️generated/visible-labels-stage.txt" 2>&1
echo "exit $?" >> "$T/🗑️generated/visible-labels-stage.txt"
