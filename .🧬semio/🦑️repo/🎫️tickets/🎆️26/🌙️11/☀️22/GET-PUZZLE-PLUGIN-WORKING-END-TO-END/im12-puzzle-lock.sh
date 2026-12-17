#!/usr/bin/env bash
# 🔒 Refreshes the puzzle plugin-root Cargo.lock offline for workspace members only, keeps a copy and reports every changed entry. Usage: im12-puzzle-lock.sh <copy path>
set -u
root=/home/deck/semio; lock="$root/✏️s/🔌️plugins/🧩️puzzle/Cargo.lock"; cp "$lock" "$1"
tc=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
export CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$tc/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/ret"
repo capacity run --memory=600 -- "$tc/cargo" update --workspace --offline --manifest-path "$root/✏️s/🔌️plugins/🧩️puzzle/Cargo.toml" 2>&1 | grep -v '^\[capacity\]' | cut -c1-200 | tail -25
echo "changed lines: $(diff "$1" "$lock" | grep -cE '^[<>]')"
echo "changed external entries:"; diff "$1" "$lock" | grep -E '^[<>] (source|checksum)' | head
diff "$1" "$lock" | grep -E '^[<>] name' | sort | uniq -c | sort -rn | head -20
