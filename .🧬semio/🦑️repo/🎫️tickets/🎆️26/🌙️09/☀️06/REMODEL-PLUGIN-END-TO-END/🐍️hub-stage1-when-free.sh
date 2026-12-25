#!/bin/sh
# ⏳️ Waits for the running remodel component build, then for the fixed repo program (its path in 🗑️generated/repo-binary.path, at the latest 19:00 or 15 minutes after that build), then describes space and builds os-hub. Usage (repo root): sh <this file>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
G="$T/🗑️generated"
ended() { { [ "$G/playground/recut-build-release.log" -nt "$G/os-hub.wait" ] && grep -q "component build exit" "$G/playground/recut-build-release.log"; } || grep -q "component build exit" "$G/playground/build-then-journey.log"; }
until ended; do sleep 20; done
limit=$(($(date +%s) + 900)); seven=$(date -j -f "%Y-%m-%d %H:%M:%S" "2026-12-23 19:00:00" +%s)
[ "$seven" -gt "$(date +%s)" ] && limit=$seven
until [ -s "$G/repo-binary.path" ] || [ "$(date +%s)" -ge "$limit" ]; do sleep 10; done
rm -f "$G/os-hub.wait"
if [ -s "$G/repo-binary.path" ]; then
  SEMIO_REPO_BINARY="$(head -1 "$G/repo-binary.path")"
  [ -x "$SEMIO_REPO_BINARY" ] || { echo "not executable: $SEMIO_REPO_BINARY"; exit 1; }
  export SEMIO_REPO_BINARY; echo "repo program $SEMIO_REPO_BINARY"
else echo "no repo program given, starting without it"; fi
SEMIO_ACCEPTANCE_UNTIL=os-hub SEMIO_ACCEPTANCE_JOBS=2 SEMIO_DISK_FLOOR_GB=6 exec sh "$T/🐍️hub-acceptance-run.sh"
