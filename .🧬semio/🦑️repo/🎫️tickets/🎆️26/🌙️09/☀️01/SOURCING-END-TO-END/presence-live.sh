#!/bin/sh
# 👥️ Live two-user presence run: dev hub owner (8789), user provisioning, link relay (control 8791), sourcing relay host (6084), then the collaboration journey in en and de. Logs in 🗑️generated/presence-live-*. Stops only the PIDs it started.
# Usage: presence-live.sh [en|de ...]        @see ./journey-collaboration.ts
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$here/../../../../../../.." && pwd)
out=${S_PRESENCE_OUTPUT_DIR:-"$here/🗑️generated"}; mkdir -p "$out"
BUN=$(repo tools list --json | jq -er '.[] | select(.id == "bun") | .command') || exit 1
[ -x "$BUN" ] || exit 1
hub=http://127.0.0.1:8789
# S_PRESENCE_OWNER_TIMEOUT_SECONDS: 0 waits while the owner lives; a positive value sets a bounded wait.
owner_timeout=${S_PRESENCE_OWNER_TIMEOUT_SECONDS:-0}
case "$owner_timeout" in ''|*[!0-9]*) echo "Invalid owner timeout" >&2; exit 1 ;; esac
langs=${*:-"en de"}
for lang in $langs; do
  case "$lang" in en|de) ;; *) echo "Unsupported language: $lang" >&2; exit 1 ;; esac
done
pids=""
cleanup() {
  for p in $pids; do kill "$p" 2>/dev/null || :; done
  for p in $pids; do wait "$p" 2>/dev/null || :; done
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
check_http() {
  curl -fsS --connect-timeout 2 --max-time 5 -o /dev/null "$1"
}
launch_owner() {
  if [ "${S_PRESENCE_LOCAL_COMPILER:-0}" = 1 ]; then
    SEMIO_OFFLOAD=never
    export SEMIO_OFFLOAD
  fi
  if [ "${S_PRESENCE_LOCAL_COMPILER:-0}" = 1 ] || [ "${S_PRESENCE_DIRECT_OWNER:-0}" = 1 ]; then
    SEMIO_SCRIPT_CAPABILITIES=$("$BUN" "$here/hub-owner-grant.ts" "$@") || exit 1
    export SEMIO_SCRIPT_CAPABILITIES
  fi
  if [ -n "${S_PRESENCE_HUB_MEMORY_MB:-}" ]; then
    exec repo capacity run --memory="$S_PRESENCE_HUB_MEMORY_MB" --cpu=1 -- repo "$@"
  fi
  exec repo "$@"
}
wait_log() {
  pid=$1; log=$2; pattern=$3; limit=$4; elapsed=0
  while kill -0 "$pid" 2>/dev/null; do
    if grep -q "$pattern" "$log" 2>/dev/null; then return 0; fi
    if [ "$limit" -gt 0 ] && [ "$elapsed" -ge "$limit" ]; then break; fi
    sleep 3; elapsed=$((elapsed + 3))
  done
  echo "Startup failed or timed out: $log" >&2
  return 1
}
cd "$root" || exit 1
ports=8791,6084
if [ "${S_PRESENCE_PRESTARTED:-0}" != 1 ]; then ports=8789,$ports; fi
S_PRESENCE_PORTS="$ports" "$BUN" -e '
  import { createServer } from "node:net";
  for (const value of process.env.S_PRESENCE_PORTS.split(",")) {
    const server = createServer();
    try {
      await new Promise((resolve, reject) => server.once("error", reject).listen(Number(value), "127.0.0.1", resolve));
      await new Promise((resolve, reject) => server.close(error => error ? reject(error) : resolve()));
    } catch (error) {
      console.error("Could not reserve loopback port " + value + " for startup: " + error.message);
      process.exit(1);
    }
  }
' || exit 1
if [ "${S_PRESENCE_PRESTARTED:-0}" = 1 ]; then
  check_http "$hub/healthz" && check_http "$hub/readyz" || exit 1
else
  if [ "${S_PRESENCE_DIRECT_OWNER:-0}" = 1 ]; then
    set -- ./📜️script.ts dev hub "$hub" --packages stdio,stdio-text,gis,sourcing,space
  else
    set -- run os-hub:local-hub-owner:release --graph-policy=current --exclude-task-dependencies
    if [ "${S_PRESENCE_LOCAL_COMPILER:-0}" = 1 ]; then set -- "$@" --offload=never; fi
    set -- "$@" -- "$hub" --packages stdio,stdio-text,gis,sourcing,space
  fi
  launch_owner "$@" > "$out/presence-live-hub.log" 2>&1 &
  pid=$!; pids="$pids $pid"
  wait_log "$pid" "$out/presence-live-hub.log" "\[dev-local-hub\] ready" "$owner_timeout" || exit 1
  check_http "$hub/healthz" && check_http "$hub/readyz" || exit 1
  "$BUN" "$here/presence-live-users.ts" "$out/presence-live-hub.log" || exit 1
fi
S_RELAY_HUB="$hub" S_RELAY_CONTROL=8791 "$BUN" "$here/presence-live-relay.ts" > "$out/presence-live-relay.log" 2>&1 &
pid=$!; pids="$pids $pid"
wait_log "$pid" "$out/presence-live-relay.log" "^relay " 60 || exit 1
relay=$(sed -n 's/^relay \(http[^ ]*\) .*/\1/p' "$out/presence-live-relay.log")
echo "hub $hub relay $relay"
repo capacity run --memory=3072 --cpu=2 -- env S_RELAY_PORT=6084 S_HUB_URL="$relay" "$BUN" "$here/serve-sourcing-relay.ts" > "$out/presence-live-serve.log" 2>&1 &
pid=$!; pids="$pids $pid"; elapsed=0
wait_log "$pid" "$out/presence-live-serve.log" "^Sourcing relay dev host ready on http://127.0.0.1:6084/" 600 || exit 1
until check_http http://127.0.0.1:6084/ 2>/dev/null; do
  if ! kill -0 "$pid" 2>/dev/null || [ "$elapsed" -ge 600 ]; then
    echo "Serve failed or timed out: $out/presence-live-serve.log" >&2
    exit 1
  fi
  sleep 3; elapsed=$((elapsed + 3))
done
echo "serve ready on 6084"
status=0
for lang in $langs; do
  for service in $pids; do
    if ! kill -0 "$service" 2>/dev/null; then
      echo "A required service stopped before the $lang journey" >&2
      exit 1
    fi
  done
  repo capacity run --memory=3072 --cpu=2 -- env JOURNEY=collaboration JOURNEY_ARTIFACTS="$out/presence-live-$lang" SOURCING_HUB_ONLY=1 SOURCING_HUB_SERVE_URL=http://127.0.0.1:6084/ SOURCING_RELAY_CONTROL=http://127.0.0.1:8791 "$BUN" "$here/journey-collaboration.ts" "$lang" > "$out/presence-live-journey-$lang.log" 2>&1 || status=1
done
exit "$status"
