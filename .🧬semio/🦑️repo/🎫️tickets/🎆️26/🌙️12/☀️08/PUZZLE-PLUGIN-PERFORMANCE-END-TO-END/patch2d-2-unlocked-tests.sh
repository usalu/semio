#!/usr/bin/env bash
# 🧪 Run the ticket's native Rust test suites with the pinned toolchain under a capacity grant, for when the installed repo's Cargo ingress refuses a newer checkout contract.
# Usage: claude-native-tests.sh <log> <memory-mb> <cargo test args...>
set -u
ticket="/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/PUZZLE-PLUGIN-PERFORMANCE-END-TO-END"
root=$(git -C "$ticket" rev-parse --show-toplevel)
cd "$root"
log=$1 memory=$2; shift 2
toolchain=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
for attempt in 1 2 3 4 5 6; do
  mark=$( { [ -f "$log" ] && wc -l < "$log"; } | tr -cd 0-9); mark=${mark:-0}
  echo "attempt $attempt $(date +%T)" >> "$log"
  CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$toolchain/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/t-${LANE:-perf}" \
    flock "$ticket/🗑️generated/cargo-build-dir.lock" repo capacity run --memory="$memory" -- "$toolchain/cargo" test --offline --jobs "${JOBS:-6}" "$@" >> "$log" 2>&1
  code=$?
  echo "attempt $attempt exit $code" | tee -a "$log"
  tail -n +"$((mark + 1))" "$log" | grep -q "^test result" && exit "$code"
  tail -n +"$((mark + 1))" "$log" | grep -qE "^error(\[E[0-9]+\])?: |could not compile" && ! tail -n +"$((mark + 1))" "$log" | grep -q "signal: 9" && exit "$code"
  sleep 90
done
exit 1
