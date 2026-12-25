#!/bin/sh
# 🏁️ Continues the site chain and prints where it stopped: go.sh [seconds]
here=$(cd "$(dirname "$0")" && pwd -P); cd "$here" || exit 2
pgrep -f site-chain-copy.sh >/dev/null || { nohup sh site-chain-copy.sh > 🗑️generated/site-chain.txt 2>&1 & sleep 12; }
sh watch-chain.sh "${1:-540}"; sh bundle-errors.sh | head -7 | cut -c1-500
