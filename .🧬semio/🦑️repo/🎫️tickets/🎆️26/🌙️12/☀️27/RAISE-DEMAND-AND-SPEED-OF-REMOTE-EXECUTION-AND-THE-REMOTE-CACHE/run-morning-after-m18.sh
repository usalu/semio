#!/bin/sh
# ⏳️ After the m18 check and the drain mark's short run have ended (its output file is the argument), runs the second check of the morning bundle on the priority lane (main session's word). Usage, from the checkout root: sh run-morning-after-m18.sh <output of the drain run>
export SEMIO_REPO_SELF_REINSTALL=off HUB_SLOT_FIRST=1
here=$(dirname "$0"); f=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/🗑️generated"; n=0
until grep -qE "tests exit|gave up|refused" "$here/🗑️generated/m18/result.txt" 2>/dev/null; do n=$((n+1)); [ $n -gt 720 ] && { echo "not started: the m18 check did not end in three hours"; rm -f "$f/lane-yield"; exit 9; }; sleep 15; done
echo "m18 ended $(date +%H:%M:%S)"; n=0
until grep -q "^end " "$1" 2>/dev/null; do n=$((n+1)); [ $n -gt 120 ] && { echo "the drain mark's run is still waiting after 30 minutes, going on"; break; }; sleep 15; done
echo "going at $(date +%H:%M:%S)"
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/hub-slot.py" remote-cache-exec sh -c 'rm -f "$1/lane-yield"; FAST_CHECK_TYPES=off exec nice sh "$2/fast-check.sh" "$HOME/.local/share/semio/rce-morning-check-stage" "$2/second-tests.txt" "$2/🗑️generated/morning"' run "$f" "$here"
code=$?; rm -f "$f/lane-yield"; cat "$here/🗑️generated/morning/result.txt"; exit $code
