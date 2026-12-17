#!/bin/bash
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/🗑️generated/ws41"; mkdir -p "$G"
export RUST_TEST_THREADS=2
for c in 🔢️sparse/🎵️subspace 🔢️sparse/🔺️ldlt 🔢️sparse 🧮️analyses/🧩️assembly 🧮️analyses; do
  n=$(echo "$c" | md5sum | cut -c1-6)
  bash "$D/ws41-eng.sh" "$G/s-eng-$n.txt" "$c" test --release
  echo "$c $n" >> "$G/s-map.txt"
done
bash "$D/ws41-ct.sh" 2d s-session semio-s-artifact-fem-2d-editor-session --release -- --test-threads 2
for t in editor_app editor_app_2 editor_live_cleanup editor_boot; do
  bash "$D/ws41-ct.sh" 2d "s-editor-$t" semio-s-artifact-fem-2d-editor --release --test "$t" --no-fail-fast
done
echo done > "$G/s-done.txt"
