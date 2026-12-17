#!/usr/bin/env bash
# 🔒 Surveys every tracked Cargo.lock with an offline locked cargo metadata run and writes one status line per lock.
set -u
R=/home/deck/semio
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END"
out="$T/🗑️generated/lock-survey.tsv"
tc=$R/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
export CARGO_HOME="$R/.cache/b/r/m/cargo/home" RUSTC="$tc/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$R/.cache/s/ret"
: > "$out"
while IFS= read -r lock; do
  dir="$R/$(dirname "$lock")"
  err=$(mktemp "$T/🗑️generated/survey-err.XXXXXX")
  cd "$dir" && "$tc/cargo" metadata --locked --offline --format-version 1 --manifest-path "$dir/Cargo.toml" >/dev/null 2>"$err"
  rc=$?
  if [ "$rc" = 0 ]; then status=ok; first=""
  else
    first=$(grep -m1 -E 'error|needs to be updated' "$err" | tr '\t' ' ' | cut -c1-220)
    if grep -qE 'needs to be updated|cannot update the lock file|--locked' "$err"; then status=stale; else status=other; fi
  fi
  printf '%s\t%s\t%s\t%s\n' "$lock" "$status" "$rc" "$first" >> "$out"
  rm -f "$err"
done < "$T/🗑️generated/lock-list.txt"
echo SURVEY-DONE >> "$out"
