#!/usr/bin/env bash
# 🔒 Refreshes the given Cargo.lock directories offline without the repo CLI wrapper (it is run inside a capacity grant). Usage: a5d14-locks.sh <dir>...
root=/home/deck/semio; cd "$root"
tc=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
export CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$tc/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/ret"
for dir in "$@"; do
  before=$(mktemp); cp "$dir/Cargo.lock" "$before"
  echo "== $dir"
  "$tc/cargo" update --workspace --offline --manifest-path "$dir/Cargo.toml" 2>&1 | tail -4 | cut -c1-200
  echo "changed external entries: $(diff "$before" "$dir/Cargo.lock" | grep -cE '^[<>] (source|checksum)')"
  diff "$before" "$dir/Cargo.lock" | grep -E '^[<>] name' | sort | uniq -c | head -8
  rm -f "$before"
done
