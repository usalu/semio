#!/bin/bash
D="$(cd "$(dirname "$0")" && pwd)"
export RUST_TEST_THREADS=2
c() { local out="$2"; for attempt in 1 2 3 4; do bash "$D/ws40-ct.sh" "$@" --release --no-fail-fast; if ! grep -q "STATUS_ACCESS_VIOLATION\|STACK_BUFFER_OVERRUN" "$D/🗑️generated/ws40/$out.txt"; then break; fi; cp "$D/🗑️generated/ws40/$out.txt" "$D/🗑️generated/ws40/$out.try$attempt"; done; }
c 3d r3d-editor semio-s-artifact-fem-3d-editor
c 3d r3d-session semio-s-artifact-fem-3d-editor-session
c 3d r3d-panels semio-s-artifact-fem-3d-editor-panels
c 2d r2d-editor semio-s-artifact-fem-2d-editor
c 2d r2d-session semio-s-artifact-fem-2d-editor-session
c 2d r2d-panels semio-s-artifact-fem-2d-editor-panels
c 2d r2d-surface semio-s-fem-app-surface
echo done > "$D/🗑️generated/ws40/suites-done.txt"
