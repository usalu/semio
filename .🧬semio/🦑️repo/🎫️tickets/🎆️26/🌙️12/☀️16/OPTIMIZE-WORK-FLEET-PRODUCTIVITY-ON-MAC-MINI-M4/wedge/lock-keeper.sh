#!/bin/bash
# 🔐️ Keeps Cargo.lock current for path-only workspace changes; reverts any refresh that would touch registry sources or checksums.
cd /Users/ueli/Documents/semio || exit 1
export RUSTC=rustc CARGO_BUILD_RUSTC=rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER=
end=$(( $(date +%s) + ${1:-14400} ))
while [ "$(date +%s)" -lt "$end" ]; do
  if ! cargo metadata --locked --offline --format-version 1 >/dev/null 2>&1; then
    cp Cargo.lock "$TMPDIR/lock-keeper.before"
    cargo update --workspace --offline >/dev/null 2>&1
    if diff -q <(grep -E '^(source|checksum)' "$TMPDIR/lock-keeper.before" | sort) <(grep -E '^(source|checksum)' Cargo.lock | sort) >/dev/null; then
      echo "$(date '+%H:%M:%S') refreshed path-only"
    else
      cp "$TMPDIR/lock-keeper.before" Cargo.lock; echo "$(date '+%H:%M:%S') reverted: registry change needed"
    fi
  fi
  sleep 120
done
