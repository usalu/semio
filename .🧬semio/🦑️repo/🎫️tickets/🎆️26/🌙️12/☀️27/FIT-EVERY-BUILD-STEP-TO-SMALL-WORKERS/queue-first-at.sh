#!/bin/sh
# ⏰️ queue-first-at.sh <HHMM> <log> <command...>: waits in the hub queue like everybody; still waiting at <HHMM>, it joins again in front. Only on the main session's word.
S="$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/hub-slot.py"
at="$1"; log="$2"; shift 2; cd "$HOME/Documents/semio" || exit 1
python3 -I "$S" lean-builds "$@" >> "$log" 2>&1 & waiter=$!
until grep -q "\[hub-slot\] started" "$log" || [ "$(date +%H%M)" -ge "$at" ]; do sleep 5; done
if ! grep -q "\[hub-slot\] started" "$log"; then kill -TERM $waiter; wait $waiter; HUB_SLOT_FIRST=1 python3 -I "$S" lean-builds "$@" >> "$log" 2>&1; exit $?; fi
wait $waiter
