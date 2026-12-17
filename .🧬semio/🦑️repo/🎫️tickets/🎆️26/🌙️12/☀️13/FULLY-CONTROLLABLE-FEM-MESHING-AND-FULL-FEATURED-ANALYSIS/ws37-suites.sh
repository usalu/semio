#!/bin/sh
cd "$(dirname "$0")"
./ws37-ct.sh session semio-s-artifact-fem-3d-editor-session --release --no-fail-fast -- --test-threads 2
./ws37-ct.sh editor semio-s-artifact-fem-3d-editor --release --no-fail-fast -- --test-threads 2
echo done > 🗑️generated/ws37/suites-done.txt
