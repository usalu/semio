#!/bin/sh
cd "$(dirname "$0")"
./ws38-ct2d.sh s2d2 semio-s-artifact-fem-2d-editor-session --release --no-fail-fast
./ws38-ct.sh vj2 semio-s-artifact-fem-3d-editor-visual-job --release --no-fail-fast
./ws38-ct.sh prof2 semio-s-artifact-fem-3d-editor-visual-job --release --lib -- --ignored ws38_direct_versus --nocapture
for c in 🔢️sparse/🎵️subspace 🔢️sparse/🔁️pcg 🔢️sparse 🔢️sparse/🔺️ldlt 🧮️analyses; do n=$(echo "$c" | tr -dc 'a-z' | head -c 12); ./ws38-eng.sh "eng-$n" "$c" test --release --no-fail-fast; done
./ws38-ct2d.sh s2d-editor semio-s-artifact-fem-2d-editor --release --no-fail-fast
echo done > 🗑️generated/ws38/suites2-done.txt
