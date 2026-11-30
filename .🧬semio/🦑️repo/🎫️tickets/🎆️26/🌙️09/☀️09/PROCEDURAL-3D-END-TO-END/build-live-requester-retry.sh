#!/bin/sh
# 🔁 Retries the native requester build while rustc is killed by external SIGTERM; usage: build-live-requester-retry.sh LOGPREFIX
cd "$(dirname "$0")/../../../../../../.." || exit 1
T="$(pwd)/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END"
B="$(ls "$(pwd)"/.cache/b/t/m/bun/*/bun | head -1)"
n=0
while [ $n -lt 8 ]; do
  n=$((n+1))
  "$B" "$T/build-live-requester.mjs" > "$T/🗑️generated/$1-$n.log" 2>&1
  grep -aq '"reason":"build-finished","success":true' "$T/🗑️generated/$1-$n.log" && { echo "ok $n" > "$T/🗑️generated/$1.status"; exit 0; }
  grep -aq "cannot update the lock file" "$T/🗑️generated/$1-$n.log" && { R=$(rustup which --toolchain nightly-2026-07-20 rustc); RUSTC_WRAPPER= RUSTC=$R CARGO_HOME="$(pwd)/.cache/b/r/m/cargo/home" "$(dirname "$R")/cargo" metadata --offline --format-version=1 --manifest-path 🌎️hub/Cargo.toml > /dev/null 2>&1; }
  sleep 20
done
echo "failed-retries" > "$T/🗑️generated/$1.status"; exit 1
