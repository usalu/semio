#!/bin/sh
# 🎬️ Stages the exported cad wasm (admitted, heavy slot) and starts the 6020 dev host under its own small `repo capacity run` reservation, outside the heavy slot because it lives on.
# Usage: stage-serve.sh   (pid of the host in 🗑️generated/serve.pid)
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd); root=$(CDPATH= cd -- "$here/../../../../../../.." && pwd); cd "$root"
BUN=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
old=$(cat "$here/🗑️generated/serve.pid" 2>/dev/null); [ -n "$old" ] && ps -p "$old" -o command= | grep -q serve-cad-native && kill "$old" && sleep 3
sh "$here/admit.sh" 3072 2 sh "$here/native-provision.sh" || exit 1
nohup /Users/ueli/.local/bin/repo capacity run --lang=en --memory=1024 --cpu=1 -- "$BUN" "$here/serve-cad-native.ts" > "$here/🗑️generated/serve.log" 2>&1 &
i=0; until curl -s -m 5 -o /dev/null http://127.0.0.1:6020/ || [ $i -gt 60 ]; do sleep 3; i=$((i+1)); done
pgrep -f serve-cad-native.ts | tail -1 > "$here/🗑️generated/serve.pid"; curl -s -m 10 -o /dev/null -w "6020 %{http_code}\n" http://127.0.0.1:6020/
staged=$(shasum -a 256 "$here/🗑️generated/native-wasm/semio_hub_cad_component.wasm" | cut -c1-64)
grep -q "$staged" .cache/b/p/m/browser/prototype/modules/📐️cad/🧾️receipt.json || { echo "STALE: the staged hub is not the exported one (cache volume remounted under the staging?)" >&2; exit 3; }
echo "serving hub $staged"
