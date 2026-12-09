#!/usr/bin/env bash
# ⏳️ Waits for an already running signed supervisor, then hands over to the relaunch loop, reusing its cut after a tooling failure.
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"; pid="$1"; digest="$2"
while kill -0 "$pid" 2>/dev/null; do sleep 15; done
f=$(ls -t "$G"/supervisor-*-hub.log | head -1)
if grep -qE '^error\[E[0-9]+\]|could not compile' "$f"; then echo "compile error $(basename "$f")"; exit 2; fi
if grep -q 'ready at' "$f"; then echo "hub ended after readiness $(basename "$f")"; exit 0; fi
echo "tooling failure; relaunching on cut ${digest:0:12}"; REUSE_DIGEST="$digest" exec "$T/relaunch-signed-loop.sh"
