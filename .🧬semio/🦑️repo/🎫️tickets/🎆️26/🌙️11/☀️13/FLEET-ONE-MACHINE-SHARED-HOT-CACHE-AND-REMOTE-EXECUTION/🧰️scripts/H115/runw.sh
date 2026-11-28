#!/bin/bash
# usage: runw.sh <watchdog|daemon> [test file relative]
S=$(cd "$(dirname "$0")" && pwd)
python3 "$S/install_watchdog.py" && python3 "$S/install_daemon.py" 2>/dev/null
RB=$(python3 "$S/mkrun.py"); BUN=$(cat "$S/BUN.txt")
case "$1" in watchdog) D="$RB/🩺️watchdog/🧪️tests";; daemon) D="$RB/🏡️resident/🏠️machine-daemon/🧪️tests";; esac
cd "$D" && nice -n 10 "$BUN" test --timeout 180000 ${2:-./🟦️.ts} 2>&1 | tail -${TAIL:-40}
