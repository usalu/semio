#!/usr/bin/env bash
# Waits for any other cargo/rustc, then runs the tests-07-2 laws matching $2 (default whole lib); $1 = log tag.
cd "$(dirname "$0")/../../../../../../.." || exit 1
T="$(cd "$(dirname "$0")" && pwd)"
while pgrep -x cargo >/dev/null || pgrep -x rustc >/dev/null; do sleep 2; done
SEMIO_SOURCE_SNAPSHOT_MODE=off repo cargo --store=shared --configuration=prototype -- test --manifest-path /Users/ueli/Documents/semio/Cargo.toml -p semio-plugin-tests-07-2 --lib --no-fail-fast -- ${2:-} > "$T/🗑️generated/time-travel-$1.log" 2>&1
echo "exit=$?" >> "$T/🗑️generated/time-travel-$1.log"
