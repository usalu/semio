#!/bin/sh
# usage: start-after.sh <pid> <script in the parent ticket's folder> <seconds>; waits until the process with that pid has ended, then starts the script once, unless another copy runs.
P="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE"
while kill -0 "$1" 2>/dev/null; do sleep 20; done
if pgrep -f "$2 $3" | grep -qv "^$$\$" && ps ax -ww -o command | grep "Python.*$2" | grep -qv grep; then echo "$2 runs already"; exit 0; fi
cd /Users/ueli/Documents/semio && exec /usr/bin/python3 -u -I "$P/$2" "$3" >> "$HOME/.local/share/semio/auto-night-2026-12-30.log" 2>&1
