#!/bin/sh
echo "closed since 30 December, 20:40: this path clones whole folders, which blocks every other write of the volume"; exit 9
# ⏱️ overlay-by-clone-one-run.sh <copy of the checkout's root files and framework with the stage laid in>: ONE stage test of the cloned-copy stage through its own path in ~/.l/oc-anew, its clone tests as the test, with `/usr/bin/time -l`. The kernel refuses every write below the live checkout.
set -u
HERE=$(cd "$(dirname "$0")" && pwd -P); LIVE=$HOME/Documents/semio; COPY=$1; LOG="$HERE/🗑️generated"
export SEMIO_REPO_CHANGES=off SEMIO_LAND_REMOTE=never SEMIO_REPO_SELF_REINSTALL=off SEMIO_TEST_FILE_OFFLOAD=never BOUNDED_NO_WRITE="$LIVE"
mkdir -p "$LOG" "$HOME/.l/oc-anew"
echo "== one-run $(date '+%H:%M:%S') load $(sysctl -n vm.loadavg)"
python3 -I "$HERE/bounded.py" --memory=1024 --minutes=25 -- /usr/bin/time -l bun "$HERE/overlay-by-clone-one-run.ts" "$COPY" stage-overlay-is-cloned-anew-stage "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🐑️clone/🧪️tests/🟦️.ts" > "$LOG/overlay-by-clone-one-run.log" 2>&1; echo "exit $?"
grep -E '^ *[0-9.]+ .*(\[stage\]|exit|passed|failed|verified)| real | maximum resident|bounded\]' "$LOG/overlay-by-clone-one-run.log"
