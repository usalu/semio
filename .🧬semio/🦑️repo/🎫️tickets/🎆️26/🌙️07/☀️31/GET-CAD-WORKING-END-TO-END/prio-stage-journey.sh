#!/bin/sh
# 🚑️ Critical-path tail without queueing: provisions the exported hub (file copies), restarts the 6020 dev host and runs the editing journey (en, de); file copies and the dev host run directly; the browser journey takes a small capacity grant (the warden ends ungranted browsers under pressure).
# Usage: prio-stage-journey.sh
# @see ./stage-serve.sh
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd); root=$(CDPATH= cd -- "$here/../../../../../../.." && pwd); cd "$root"
BUN=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
old=$(cat "$here/🗑️generated/serve.pid" 2>/dev/null); [ -n "$old" ] && ps -p "$old" -o command= | grep -q serve-cad-native && kill "$old" && sleep 3
sh "$here/native-provision.sh"; echo "provision exit $?"
nohup "$BUN" "$here/serve-cad-native.ts" > "$here/🗑️generated/serve.log" 2>&1 &
echo $! > "$here/🗑️generated/serve.pid"
i=0; until curl -s -m 5 -o /dev/null http://127.0.0.1:6020/ || [ $i -gt 80 ]; do sleep 3; i=$((i+1)); done
curl -s -m 10 -o /dev/null -w "6020 %{http_code}\n" http://127.0.0.1:6020/
staged=$(shasum -a 256 "$here/🗑️generated/native-wasm/semio_hub_cad_component.wasm" | cut -c1-64)
grep -q "$staged" .cache/b/p/m/browser/prototype/modules/📐️cad/🧾️receipt.json && echo "serving hub $staged" || echo "STALE staged hub"
JOURNEY=journey-editing /Users/ueli/.local/bin/repo capacity run --lang=en --memory=2048 --cpu=2 -- "$BUN" "$here/cad-journey-editing.ts" en de > "$here/🗑️generated/stage-editing.txt" 2>&1; echo "editing exit $?"
cp "$here/🗑️generated/journey/cad-journey-editing.json" "$here/🗑️generated/stage-editing.json" 2>/dev/null
echo "prio done $(date +%T)"
