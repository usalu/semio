#!/bin/bash
# 🚀️ Serves the release trial on 6199, boots the 2D editor in one headless Chromium, then quits both. Usage: host-consistency-boot.sh [steps.json]
cd "$(dirname "$0")" || exit 1; mkdir -p 🗑️generated/shots
python3 -I site-serve.py 🗑️generated/site-trial-release 🗑️generated/host-consistency-server.log & server=$!
trap 'kill $server' EXIT; sleep 1; node site-browser.mjs "${1:-host-consistency-boot.json}"
