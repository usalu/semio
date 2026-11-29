#!/bin/sh
# 🛰️ Starts the real hub relay for sourcing presence: `os-hub:local-hub-owner` on 8789 with the sourcing component in its dev catalog, then the hub-linked sourcing editor on 6083 (never 6081). Logs go to 🗑️generated; stop with the printed PIDs (only those).
# Usage: serve-sourcing-relay.sh        @see ./serve-sourcing-relay.ts
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$here/../../../../../../.." && pwd)
out="$here/🗑️generated"; mkdir -p "$out"
hub=${S_HUB_URL:-http://127.0.0.1:8789}
BUN=$(ls -d ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
cd "$root" || exit 1
repo run os-hub:local-hub-owner -- "$hub" --packages stdio,gis,sourcing,space > "$out/relay-hub.txt" 2>&1 &
echo "hub owner pid $!"
until grep -q "\[dev-local-hub\] ready" "$out/relay-hub.txt" 2>/dev/null; do sleep 5; done
S_HUB_URL="$hub" "$BUN" "$here/serve-sourcing-relay.ts" > "$out/relay-serve.txt" 2>&1 &
echo "serve pid $!"
until grep -q "ready on" "$out/relay-serve.txt" 2>/dev/null; do sleep 2; done
echo "relay host ready on http://127.0.0.1:6083/ (hub $hub)"
wait
