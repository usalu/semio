#!/usr/bin/env bash
# 🔁️ Relaunches the signed Hub until it is ready or Rust reports a compile error; tooling failures from concurrent live edits are retried.
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
for attempt in $(seq 1 30); do
  before=$(ls -t "$G"/supervisor-*-hub.log 2>/dev/null | head -1)
  "$T/relaunch-signed-hub.sh"
  after=$(ls -t "$G"/supervisor-*-hub.log 2>/dev/null | head -1)
  if [ "$after" != "$before" ] && grep -qE '^error\[E[0-9]+\]|could not compile' "$after"; then echo "compile error attempt $attempt $(basename "$after")"; exit 2; fi
  if [ "$after" != "$before" ] && grep -q 'ready at' "$after"; then echo "hub ended after readiness attempt $attempt"; exit 0; fi
  if [ "$after" != "$before" ] && grep -q '"reason":"compiler-artifact"' "$after"; then export REUSE_DIGEST="$(grep -o '^cut [a-f0-9]*' "$G/relaunch-loop.log" | tail -1 | cut -c5-)"; fi
  echo "tooling failure attempt $attempt; retrying in 60 s${REUSE_DIGEST:+ on cut ${REUSE_DIGEST:0:12}}"; sleep 60
done
