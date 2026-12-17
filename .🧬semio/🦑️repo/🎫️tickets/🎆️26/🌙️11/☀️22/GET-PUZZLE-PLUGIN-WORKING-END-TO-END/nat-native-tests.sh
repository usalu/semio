#!/usr/bin/env bash
# 🧪 Run the ticket's native Rust test suites with the pinned toolchain under a capacity grant, for when the installed repo's Cargo ingress refuses a newer checkout contract.
# Usage: claude-native-tests.sh <log> <memory-mb> <cargo test args...>
set -u
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(git -C "$ticket" rev-parse --show-toplevel)
cd "$root"
log=$1 memory=$(( $2 > 7000 ? 7000 : $2 )); shift 2; mkdir -p "$root/.cache/s/nat"
descendants() { echo "$1"; for c in $(ps -o pid= --ppid "$1"); do descendants "$c"; done; }
toolchain=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
for attempt in 1 2 3 4 5 6; do
  mark=$( { [ -f "$log" ] && wc -l < "$log"; } | tr -cd 0-9); mark=${mark:-0}
  echo "attempt $attempt $(date +%T)" >> "$log"
  CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$toolchain/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/nat" \
    flock "$root/.cache/s/nat/lane.lock" repo capacity run --memory="$memory" -- "$toolchain/cargo" test --offline --locked --jobs "${NAT_JOBS:-2}" "$@" >> "$log" 2>&1 &
  wrapper=$!
  seen=0 idle=0
  while kill -0 "$wrapper" 2>/dev/null; do
    if descendants "$wrapper" | xargs -r ps -o comm= -p 2>/dev/null | grep -q '^cargo$'; then seen=1 idle=0; elif [ "$seen" = 1 ]; then idle=$((idle + 5)); fi
    [ "$idle" -ge 60 ] && { echo "watchdog: wrapper $wrapper outlived cargo by 60s" >> "$log"; kill $(descendants "$wrapper") 2>/dev/null; }
    sleep 5
  done
  wait "$wrapper"
  code=$?
  echo "attempt $attempt exit $code" | tee -a "$log"
  tail -n +"$((mark + 1))" "$log" | grep -q "^test result" && exit "$code"
  [ "$code" != 143 ] && tail -n +"$((mark + 1))" "$log" | grep -qE "^error(\[E[0-9]+\])?: |could not compile" && ! tail -n +"$((mark + 1))" "$log" | grep -qE "signal: 9|No space left on device|extern location for .* does not exist|No such file or directory \(os error 2\)|E0463|Closed repository cache partition declaration required" && exit "$code"
  sleep 300
done
exit 1
