#!/bin/sh
# ⏳️ Ends when one of the named light runs has ended or was cut off, and prints their states. Usage: wait-for-light.sh <pattern>
K="$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/light-keeper.py"
until python3 -I "$K" status 2>/dev/null | grep -E "$1" | grep -qE '^(ended|cut off)'; do sleep 120; done
python3 -I "$K" status | grep -E "$1"
