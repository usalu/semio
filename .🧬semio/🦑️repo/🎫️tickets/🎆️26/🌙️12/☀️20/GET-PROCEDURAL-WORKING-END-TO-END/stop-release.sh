#!/bin/bash
# ⏹️ Ends the release component build with its whole process tree; the lane and finished units stay. Usage: stop-release.sh
tree() { local child; for child in $(pgrep -P "$1"); do tree "$child"; done; echo "$1"; }
run="$(pgrep -f 'second-build/release\.sh' | head -1)"; [ -n "$run" ] || { echo "not running"; exit 0; }
kill $(tree "$run") 2>/dev/null; for _ in $(seq 1 30); do pgrep -f 'components describe' > /dev/null || break; sleep 1; done; echo stopped
