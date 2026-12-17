#!/bin/sh
cd "$(dirname "$0")"
mkdir -p 🗑️generated/ws34
./ws34-ct.sh ws34/r-lane semio-s-artifact-fem-3d-editor-visual-job --release --lib -- fem3d_numerical_child
./ws34-ct.sh ws34/r-session semio-s-artifact-fem-3d-editor-session --release --no-fail-fast
./ws34-ct.sh ws34/r-editor semio-s-artifact-fem-3d-editor --release --no-fail-fast
echo done > 🗑️generated/ws34/r-done.txt
