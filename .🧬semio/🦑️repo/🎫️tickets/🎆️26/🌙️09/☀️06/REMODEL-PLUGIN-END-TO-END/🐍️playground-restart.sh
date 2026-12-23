#!/bin/sh
# 🔄️ Publishes the shard worker of the playground copy and restarts the playground server on port 60345, so that the newest build is activated (--serve-existing activates only at start). Usage (repo root): sh <this file>
ticket="$(cd "$(dirname "$0")" && pwd)"
out="$ticket/🗑️generated/playground"
port="${S_OS_PORT:-60345}"
sh "$ticket/🐍️publish-shard-worker.sh" || exit 3
sh "$ticket/🐍️playground-stop.sh" || exit 4
nohup sh "$ticket/🐍️playground-serve.sh" release > "$out/playground-serve.log" 2>&1 < /dev/null &
waited=0
until curl -s -o /dev/null -f "http://127.0.0.1:$port/"; do [ "$waited" -lt 600 ] || { echo "server did not answer"; tail -5 "$out/react-serve.log"; exit 5; }; sleep 2; waited=$((waited + 2)); done
grep -a "Activated" "$out/react-serve.log" | tail -1 | cut -c1-200
