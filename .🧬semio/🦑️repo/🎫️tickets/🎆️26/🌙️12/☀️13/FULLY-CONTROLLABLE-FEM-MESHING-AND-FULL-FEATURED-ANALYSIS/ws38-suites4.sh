#!/bin/sh
cd "$(dirname "$0")"
./ws38-ct2d.sh s2d-editor4 semio-s-artifact-fem-2d-editor --release --no-fail-fast -- edit_while_running
./ws38-ct2d.sh s2d4 semio-s-artifact-fem-2d-editor-session --release --no-fail-fast
./ws38-ct.sh vj4 semio-s-artifact-fem-3d-editor-visual-job --release --lib -- direct_static settle
echo done > 🗑️generated/ws38/suites4-done.txt
