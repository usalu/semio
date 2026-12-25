#!/bin/sh
# 👀️ Waits until the site chain ends or its stage changes, at most the given seconds, then prints where it stands: watch-chain.sh <seconds>
here=$(cd "$(dirname "$0")" && pwd -P); chain="$here/🗑️generated/site-chain.txt"; before=$(cat "$chain"); n=0
while [ $n -lt "$1" ]; do pgrep -f 'site-chain-copy.sh' >/dev/null || break; [ "$(cat "$chain")" = "$before" ] || { sleep 3; break; }; sleep 5; n=$((n+5)); done
date '+%H:%M:%S'; pgrep -f 'site-chain-copy.sh' >/dev/null && echo running || echo ENDED; tail -4 "$chain" | cut -c1-300
log=$(ls -t "$here/🗑️generated/site"/*.log | head -1); echo "$(basename "$log")"; grep -a '^\[native-build\]' "$log" | tail -1 | cut -c1-300; grep -av '^\[capacity\]\|"activity"\|still running' "$log" | tail -2 | cut -c1-260
