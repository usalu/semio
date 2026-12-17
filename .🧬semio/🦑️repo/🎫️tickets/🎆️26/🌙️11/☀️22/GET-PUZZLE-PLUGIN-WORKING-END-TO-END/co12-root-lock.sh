#!/usr/bin/env bash
# 🔒 Refreshes the root Cargo.lock offline for workspace members only and reports every changed entry.
set -u
root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel); cd "$root"; before=$1; cp Cargo.lock "$before"
tc=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
export CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$tc/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/ret"
repo capacity run --memory=600 -- "$tc/cargo" update --workspace --offline --manifest-path Cargo.toml 2>&1 | grep -v '^\[capacity\]' | cut -c1-200 | tail -25
echo "changed lines: $(diff "$before" Cargo.lock | grep -cE '^[<>]')"
echo "changed external entries:"; diff "$before" Cargo.lock | grep -E '^[<>] (source|checksum)' | head
diff "$before" Cargo.lock | grep -E '^[<>] name' | sort | uniq -c | sort -rn | head -20
