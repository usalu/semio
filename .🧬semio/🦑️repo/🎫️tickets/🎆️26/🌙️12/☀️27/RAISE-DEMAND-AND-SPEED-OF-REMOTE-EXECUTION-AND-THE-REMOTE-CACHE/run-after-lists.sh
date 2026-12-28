#!/bin/sh
# ⏳️ Waits until the check of the package lists has ended, at most 20 minutes, then runs one stage on the fast lane (main session, 27 December). Usage, from the checkout root: sh run-after-lists.sh <stage> <list> <log folder>
export SEMIO_REPO_SELF_REINSTALL=off HUB_SLOT_FIRST=1
here=$(dirname "$0"); n=0
while [ $n -lt 80 ] && ! grep -q "tests exit" "$here/🗑️generated/membership/result.txt"; do sleep 15; n=$((n+1)); done
echo "waited $((n*15)) s"; tail -1 "$here/🗑️generated/membership/result.txt"
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/hub-slot.py" remote-cache-exec nice sh "$here/fast-check.sh" "$1" "$2" "$3"
code=$?; cat "$3/result.txt"; exit $code
