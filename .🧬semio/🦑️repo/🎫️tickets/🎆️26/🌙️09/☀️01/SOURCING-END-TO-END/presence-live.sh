#!/bin/sh
# 👥️ Live two-user presence run: dev hub owner (8789), user provisioning, link relay (control 8791), the official sourcing serve (6084) behind the relay, then the collaboration journey in en and de. Logs in 🗑️generated/presence-live-*. Stops only the PIDs it started.
# Usage: presence-live.sh [en|de ...]        @see ./journey-collaboration.ts
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$here/../../../../../../.." && pwd)
out="$here/🗑️generated"; mkdir -p "$out"
BUN=$(ls -d ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
hub=http://127.0.0.1:8789
pids=""
trap 'for p in $pids; do kill "$p" 2>/dev/null; done' EXIT INT TERM
cd "$root" || exit 1
repo capacity run --memory=1536 --cpu=1 -- repo run os-hub:local-hub-owner -- "$hub" > "$out/presence-live-hub.log" 2>&1 &
pids="$pids $!"
until grep -q "\[dev-local-hub\] ready" "$out/presence-live-hub.log" 2>/dev/null; do sleep 3; done
S_RELAY_HUB="$hub" S_RELAY_CONTROL=8791 "$BUN" "$here/presence-live-relay.ts" > "$out/presence-live-relay.log" 2>&1 &
pids="$pids $!"
until grep -q "^relay " "$out/presence-live-relay.log" 2>/dev/null; do sleep 1; done
relay=$(sed -n 's/^relay \(http[^ ]*\) .*/\1/p' "$out/presence-live-relay.log")
echo "hub $hub relay $relay"
"$BUN" "$here/presence-live-users.ts" "$out/presence-live-hub.log" || exit 1
( cd "$root/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript" && S_OS_PORT=6084 S_HUB_URL="$relay" SEMIO_VITE_HMR=0 repo capacity run --memory=3072 --cpu=2 -- repo ./📜️script.ts serve sourcing react prototype ) > "$out/presence-live-serve.log" 2>&1 &
pids="$pids $!"
until curl -sf -o /dev/null http://127.0.0.1:6084/; do sleep 3; done
echo "serve ready on 6084"
langs=${*:-"en de"}
for lang in $langs; do
  repo capacity run --memory=3072 --cpu=2 -- env JOURNEY=collaboration SOURCING_HUB_ONLY=1 SOURCING_HUB_SERVE_URL=http://127.0.0.1:6084/ SOURCING_RELAY_CONTROL=http://127.0.0.1:8791 "$BUN" "$here/journey-collaboration.ts" $lang > "$out/presence-live-journey-$lang.log" 2>&1
done
