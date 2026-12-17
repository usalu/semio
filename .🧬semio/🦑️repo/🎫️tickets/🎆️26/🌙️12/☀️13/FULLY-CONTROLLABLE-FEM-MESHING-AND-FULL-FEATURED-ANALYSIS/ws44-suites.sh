#!/bin/bash
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/🗑️generated/ws44"; mkdir -p "$G"
export RUST_TEST_THREADS=2
prune() { find /c/semio/.cache/t/m17 \( -name '*.pdb' -o -name '*.d' -o -name incremental \) -prune -exec rm -rf {} + 2>/dev/null; }
for c in 🔢️sparse/🎵️subspace 🔢️sparse/🔺️ldlt 🔢️sparse/🔁️pcg 🔢️sparse 🧮️analyses; do
  n=$(echo "$c" | md5sum | cut -c1-6)
  bash "$D/ws44-eng.sh" "$G/r-eng-$n.txt" "$c" test --release --no-fail-fast
  echo "$c $n" >> "$G/r-map.txt"
done
prune
bash "$D/ws44-ct.sh" r-3d-engine semio-s-artifact-fem-3d-engine --release --no-fail-fast
bash "$D/ws44-ct.sh" r-3d-visual-job semio-s-artifact-fem-3d-editor-visual-job --release --no-fail-fast
prune
bash "$D/ws44-ct.sh" r-3d-session semio-s-artifact-fem-3d-editor-session --release --no-fail-fast
bash "$D/ws44-ct.sh" r-3d-editor semio-s-artifact-fem-3d-editor --release --no-fail-fast
prune
WS44_DIR=◻️2d bash "$D/ws44-ct.sh" r-2d-session semio-s-artifact-fem-2d-editor-session --release --no-fail-fast
WS44_DIR=◻️2d bash "$D/ws44-ct.sh" r-2d-editor semio-s-artifact-fem-2d-editor --release --no-fail-fast
echo done > "$G/r-done.txt"
