#!/bin/sh
# 🎟️ queue-when-room.sh <log> <most waiting> <command...>: joins the hub queue for lean-builds only while at most <most waiting> of our steps wait there.
S="$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/hub-slot.py"
log="$1"; most="$2"; shift 2; cd "$HOME/Documents/semio" || exit 1
while [ "$(python3 -I "$S" status | grep -c '^waiting:.*"lean-builds"')" -gt "$most" ]; do sleep 5; done
python3 -I "$S" lean-builds "$@" >> "$log" 2>&1
