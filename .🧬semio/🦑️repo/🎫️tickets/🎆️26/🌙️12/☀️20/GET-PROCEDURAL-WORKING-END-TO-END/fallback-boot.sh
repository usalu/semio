#!/bin/bash
# 🛟️ Serves a site folder on 6199 and runs one steps file in one capped headless Chromium: fallback-boot.sh <site> <steps.json> <log>
cd "$(dirname "$0")" || exit 1
while lsof -nP -iTCP:6199 -sTCP:LISTEN >/dev/null || pgrep -f "browser.mjs" >/dev/null; do sleep 5; done
python3 -I site-serve.py "$1" 🗑️generated/graft/server.log 2>/dev/null & server=$!; trap "kill $server" EXIT; sleep 1
node fallback-browser.mjs "$2" "$3"
