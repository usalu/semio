#!/bin/bash
# 🚀️ Serves a site folder on 6199 and runs one steps file in one capped headless Chromium, console with times into <log>: graft-boot.sh <site> <steps.json> <log>
cd "$(dirname "$0")" || exit 1
python3 -I site-serve.py "$1" 🗑️generated/graft-server.log 2>/dev/null & server=$!; trap 'kill $server' EXIT; sleep 1
node panic-2d-browser.mjs "$2" "$3"
