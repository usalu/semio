#!/bin/sh
# ⏳️ Waits for the end of the check of cache-gc-unknown-stays-2-stage, at most two hours, then runs the supervised image trial in the next free slot (main session's word). Usage, from the checkout root: sh run-trial-after-stays2.sh
export SEMIO_REPO_SELF_REINSTALL=off HUB_SLOT_FIRST=1
here=$(dirname "$0"); n=0
while ! grep -qE "tests exit|refused" "$here/🗑️generated/stays2/result.txt" 2>/dev/null; do n=$((n+1)); [ $n -gt 480 ] && { echo "not started: the check of stays-2 did not end in two hours"; exit 9; }; sleep 15; done
sleep 5
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/hub-slot.py" remote-cache-exec nice sh "$here/image-trial.sh" "$HOME/.local/share/semio/rce-image-check-stage" "$here/image-tests.txt" "$here/🗑️generated/image"
code=$?; cat "$here/🗑️generated/image/trial.txt" "$here/🗑️generated/image/result.txt"; exit $code
