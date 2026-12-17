#!/bin/sh
cd "$(dirname "$0")"
mkdir -p 🗑️generated/ws38
./ws38-ct2d.sh s2d semio-s-artifact-fem-2d-editor-session --release --no-fail-fast
./ws38-ct.sh vj semio-s-artifact-fem-3d-editor-visual-job --release --no-fail-fast
./ws38-ct.sh s3d semio-s-artifact-fem-3d-editor-session --release --no-fail-fast
./ws38-ct.sh e3d semio-s-artifact-fem-3d-editor --release --no-fail-fast
echo done > 🗑️generated/ws38/suites-done.txt
