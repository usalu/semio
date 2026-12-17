#!/bin/sh
# 3D release suites then the host-side Rust edits, one after the other in lane m5
H="$(cd "$(dirname "$0")" && pwd)"
sh "$H/ws32-ct.sh" ws32-editor semio-s-artifact-fem-3d-editor --release
sh "$H/ws32-ct.sh" ws32-session semio-s-artifact-fem-3d-editor-session --release --lib
echo done > "$H/🗑️generated/ws32-suites-done.txt"
