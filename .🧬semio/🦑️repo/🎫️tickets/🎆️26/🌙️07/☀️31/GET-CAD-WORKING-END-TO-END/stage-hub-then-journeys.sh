#!/bin/sh
# 🔗️ After the extension builds: rebuilds the hub wasm, restages, restarts 6020 and runs the editing journey (en, de).
# Usage: stage-hub-then-journeys.sh
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd); cd "$here/../../../../../../.."
while ! grep -q "ext3 exit" "$here/🗑️generated/stage-build3.log"; do sleep 15; done
WASM_MB=4400 ONLY_HUB=1 sh "$here/native-wasm-build.sh"; echo "hub exit $?"
sh "$here/stage-serve.sh"; echo "stage exit $?"
BUN=$(ls -d ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
JOURNEY=journey-editing sh "$here/browser-turn.sh" "$BUN" "$here/cad-journey-editing.ts" en de > "$here/🗑️generated/stage-editing.txt" 2>&1; echo "editing exit $?"
cp "$here/🗑️generated/journey/cad-journey-editing.json" "$here/🗑️generated/stage-editing.json" 2>/dev/null
