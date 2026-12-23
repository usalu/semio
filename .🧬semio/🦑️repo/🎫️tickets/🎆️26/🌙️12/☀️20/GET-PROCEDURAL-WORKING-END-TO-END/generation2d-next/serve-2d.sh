#!/bin/bash
# 🚦️ Builds and serves generation2d on 6021 from the capture 🗑️generated/snapshot-taken names (shared with the 3D build; never remove it). Own terminal; stays in the foreground. Usage: bash serve-2d.sh, then journeys-2d.sh.
set -u
ticket="$(cd "$(dirname "$0")/.." && pwd)" || exit 1
cd "$ticket/../../../../../../.." || exit 1
G="$ticket/🗑️generated"; mkdir -p "$G/served-a"
[ -e "$G/snapshot-taken" ] || { echo "no capture marker: ask before a new capture is taken" >&2; exit 1; }
if pgrep -f 'start-build\.sh' >/dev/null; then echo "another build loop is running: one build at a time" >&2; exit 1; fi
if lsof -nP -iTCP:6021 -sTCP:LISTEN >/dev/null; then echo "port 6021 is taken" >&2; exit 1; fi
sysctl -n vm.swapusage; df -h .
S_OS_PORT=6021 exec bash "$ticket/start-build.sh" generation2d "$G/g2d-build.log"
