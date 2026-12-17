#!/usr/bin/env bash
# 🔧 Runs one cargo command under a 2500 MB repo capacity grant and retries when the memory warden (143) or the capacity gate (75) ends it. Usage: a5d14-cargo.sh <log> <cargo args...>
set -u
log=$(realpath -m "$1"); shift
root=/home/deck/semio
tc=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
export CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$tc/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/ret"
cd "$root"
for try in $(seq 1 20); do
  repo capacity run --memory=2500 -- "$tc/cargo" "$@" > "$log" 2>&1
  echo "cargo exit $?" >> "$log"
  grep -aqE '^cargo exit (143|75)$' "$log" || break
  cp "$log" "${log%.log}-try$try.log"; sleep 90
done
echo "cargo done" >> "$log"
