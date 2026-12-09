#!/usr/bin/env bash
# usage: run-until-done.sh <n> <package-dir> <cargo args...>; retries a cargo test killed mid-build (143/137), keeping incremental progress
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END"
n="$1"; dir="$2"; shift 2
rm -f "$T/🗑️generated/enc-test-$n.done"
for try in $(seq 1 40); do
  "$T/cargo-env.sh" "$dir" "$@" >> "$T/🗑️generated/enc-test-$n.txt" 2>&1; code=$?
  echo "attempt $try exit $code" >> "$T/🗑️generated/enc-test-$n.attempts"
  [ $code -ne 143 ] && [ $code -ne 137 ] && break
done
echo "EXIT $code" > "$T/🗑️generated/enc-test-$n.done"
