#!/bin/sh
# 🚑️ Critical path first: takes the heavy lock as soon as it frees (1 s polling), then rebuilds the hub wasm, restages 6020 and runs the editing journey (en, de) under that one admission.
# Usage: prio-hub-journeys.sh
# @see ./stage-hub-then-journeys.sh
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd); cd "$here/../../../../../../.."
lock=/Users/ueli/t/cad-heavy.lock
until mkdir "$lock" 2>/dev/null; do p=$(cat "$lock/pid" 2>/dev/null); [ -n "$p" ] && ! kill -0 "$p" 2>/dev/null && rm -rf "$lock"; sleep 1; done
token="prio-$$-$(date +%s)"; echo $$ > "$lock/pid"; echo "$token" > "$lock/token"; echo "prio-hub-journeys (hub wasm, restage, editing journey)" > "$lock/command"
trap 'rm -rf "$lock"' EXIT; trap 'exit 130' INT TERM
export CAD_ADMITTED=$token
WASM_MB=4400 ONLY_HUB=1 sh "$here/native-wasm-build.sh"; echo "hub exit $?"
sh "$here/stage-serve.sh"; echo "stage exit $?"
BUN=$(ls -d ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
JOURNEY=journey-editing sh "$here/admit.sh" 3072 2 "$BUN" "$here/cad-journey-editing.ts" en de > "$here/🗑️generated/stage-editing.txt" 2>&1; echo "editing exit $?"
cp "$here/🗑️generated/journey/cad-journey-editing.json" "$here/🗑️generated/stage-editing.json" 2>/dev/null
echo "prio done $(date +%T)"
