#!/usr/bin/env bash
# 🔒 Refreshes the Cargo.lock of the given workspace directories offline, workspace members only, and prints the changed package entries.
set -u
root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel); cd "$root"
tc=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
export CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$tc/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/ret"
for dir in "$@"; do
  before=$(mktemp); cp "$dir/Cargo.lock" "$before"
  echo "== $dir"
  repo capacity run --memory=600 -- "$tc/cargo" update --workspace --offline --manifest-path "$dir/Cargo.toml" 2>&1 | grep -v '^\[capacity\]' | cut -c1-200 | tail -12
  echo "changed external entries: $(diff "$before" "$dir/Cargo.lock" | grep -cE '^[<>] (source|checksum)')"
  diff "$before" "$dir/Cargo.lock" | grep -E '^[<>] name' | sort | uniq -c | head -12
  rm -f "$before"
done
