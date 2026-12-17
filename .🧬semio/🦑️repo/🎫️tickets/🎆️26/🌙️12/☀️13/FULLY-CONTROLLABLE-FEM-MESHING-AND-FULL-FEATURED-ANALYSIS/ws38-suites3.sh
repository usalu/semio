#!/bin/sh
cd "$(dirname "$0")"
./ws38-eng.sh eng3-sub 🔢️sparse/🎵️subspace test --release
./ws38-ct2d.sh s2d3 semio-s-artifact-fem-2d-editor-session --release --no-fail-fast
./ws38-ct2d.sh s2d-editor3 semio-s-artifact-fem-2d-editor --release --no-fail-fast -- edit_while_running
./ws38-ct.sh vj3 semio-s-artifact-fem-3d-editor-visual-job --release --lib -- direct_static
echo done > 🗑️generated/ws38/suites3-done.txt
