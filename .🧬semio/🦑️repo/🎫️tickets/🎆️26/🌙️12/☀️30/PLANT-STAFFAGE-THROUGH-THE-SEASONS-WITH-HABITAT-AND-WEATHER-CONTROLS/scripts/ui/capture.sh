#!/bin/bash
# 📸️ Takes every screenshot case, restarting the dev server whenever the memory warden ends it. Usage: capture.sh [case…]
T="$(cd "$(dirname "$0")/../.." && pwd)"; out="$T/🗑️generated/ui"
CMD=$(python3 -c "import json;print([c for c in json.load(open('/Users/ueli/Documents/semio/.claude/launch.json'))['configurations'] if c['name']=='staffage-site-native'][0]['runtimeArgs'][1])")
for name in "$@"; do
  for attempt in 1 2 3 4; do
    if ! curl -s -m 20 -o /dev/null http://localhost:6072/; then
      (cd /Users/ueli/Documents/semio && nohup sh -c "$CMD" > "$out/vite.log" 2>&1 &)
      for i in $(seq 1 30); do curl -s -m 20 -o /dev/null http://localhost:6072/ && break; sleep 2; done
    fi
    result=$(cd "$out" && timeout 150 node "$T/scripts/ui/shots.mjs" "$out" "$name" 2>&1 | grep -E " overflow | FAILED " | cut -c1-400)
    case "$result" in *overflow*) break;; esac
    sleep 15
  done
  echo "$result"
done
