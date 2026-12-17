#!/usr/bin/env bash
# 🔎 Direct cargo test of layout-run in the ret build folder, retrying while other agents' in-flight edits break the build. Usage: alr14-run.sh <log>
ticket=$(cd "$(dirname "$0")" && pwd); root=$(git -C "$ticket" rev-parse --show-toplevel); log=$1
toolchain=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
M="$root/🧰️framework/🔨️modules/🕸️graph/⏯️layout-run/📦️packages/🦀️rust/Cargo.toml"
for n in $(seq 1 40); do
  CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$toolchain/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/ret" CARGO_BUILD_BUILD_DIR="$root/.cache/s/ret/b" "$toolchain/cargo" test --offline --jobs 2 --manifest-path "$M" --lib > "$log" 2>&1
  c=$?
  grep -q "could not compile\|cannot update the lock" "$log" || break
  sleep 30
done
echo "exit $c" >> "$log"
