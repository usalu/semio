#!/bin/sh
echo "closed since 30 December, 20:40: this path clones whole folders, which blocks every other write of the volume"; exit 9
# ⏱️ overlay-by-clone-timing.sh <copy of the framework with the stage laid in>: three stage tests in a base of its own (~/.l/oc-anew), each with `/usr/bin/time -l` over its process tree, each booked at 1024 MB through `bounded.py`: the staged path on an empty base (it leaves the copy the next one starts from), live's path on that copy (its typical run: listing and walk), the staged path on live's copy (its typical run). Then the set-aside copy is removed, timed apart. The kernel refuses every write below the live checkout (`BOUNDED_NO_WRITE`).
set -u
HERE=$(cd "$(dirname "$0")" && pwd -P); LIVE=$HOME/Documents/semio; COPY=$1; LOG="$HERE/🗑️generated"
export SEMIO_REPO_CHANGES=off SEMIO_LAND_REMOTE=never SEMIO_REPO_SELF_REINSTALL=off SEMIO_TEST_FILE_OFFLOAD=never BOUNDED_NO_WRITE="$LIVE"
shut() { python3 -I "$HERE/bounded.py" --memory=1024 --minutes=25 -- /usr/bin/time -l bun "$@"; }
mkdir -p "$LOG" "$HOME/.l/oc-anew"
run() { echo "== $1 $(date '+%H:%M:%S') load $(sysctl -n vm.loadavg)"; shut "$HERE/overlay-by-clone-timing.ts" "$2" > "$LOG/overlay-by-clone-$1.log" 2>&1; echo "exit $?"; grep -E '^ *[0-9.]+ .*(\[stage\]|exit|passed|failed)| real | maximum resident|bounded\]' "$LOG/overlay-by-clone-$1.log"; }
run 1-clone-first "$COPY"
run 2-live "$LIVE"
run 3-clone "$COPY"
echo "== removal of the set-aside copy $(date '+%H:%M:%S')"
shut "$COPY/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🐑️clone/🧹️sweep/🟦️.ts" "$HOME/.l/oc-anew" > "$LOG/overlay-by-clone-removal.log" 2>&1; echo "exit $?"; grep -vE "^\[capacity\] waiting" "$LOG/overlay-by-clone-removal.log" | tail -12; ls "$HOME/.l/oc-anew"
