#!/usr/bin/env bash
# 🔬 Run every test of one finished Rust test program in a process of its own, so an abort in one cannot hide the others.
# Usage: run-each-test.sh <package-dir> <test-binary> [seconds-per-test]
cd "$1" || exit 2
export CARGO_MANIFEST_DIR="$PWD" RUST_MIN_STACK=67108864
output=$(mktemp)
for name in $("$2" --list 2>/dev/null | sed -n 's/: test$//p'); do
  timeout "${3:-60}" "$2" "$name" --exact --test-threads=1 --nocapture > "$output" 2>&1
  code=$?
  echo "exit $code $name"
  [ $code = 0 ] || grep -aE 'panicked at|^\[' -A3 "$output" | grep -avE '^--$|RUST_BACKTRACE' | cut -c1-420 | awk '!seen[$0]++' | head -14
done
rm -f "$output"
