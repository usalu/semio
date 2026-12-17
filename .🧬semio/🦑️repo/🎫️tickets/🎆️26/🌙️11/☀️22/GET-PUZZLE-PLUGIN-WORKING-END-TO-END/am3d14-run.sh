#!/usr/bin/env bash
# 🔁 Runs one cargo test in the ret build folder behind the capacity queue and resubmits with its place after exit 75. Usage: am3d14-run.sh <log> <memory-mb> <cargo test args...>
set -u
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(git -C "$ticket" rev-parse --show-toplevel)
cd "$root"
log=$1 memory=$2; shift 2
toolchain=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
since=$(date +%s%3N)
: > "$log"
while :; do
  CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$toolchain/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/ret" CARGO_BUILD_BUILD_DIR="$root/.cache/s/ret/b" \
    repo capacity run --memory="$memory" --queued-since="$since" -- "$toolchain/cargo" test --offline --locked --jobs 2 "$@" > "$log.part" 2>&1
  code=$?
  cat "$log.part" >> "$log"; rm -f "$log.part"
  tries=$((${tries:-0}+1))
  if [ "$code" = 75 ]||{ [ "$code" = 143 ]&&[ "$tries" -lt 4 ]; }; then continue; fi
  if [ "$code" = 2 ] && grep -q "Original physical lock file required" "$log" && [ "$tries" -lt 6 ]; then continue; fi
  break
done
echo "exit $code" >> "$log"
