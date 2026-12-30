#!/bin/bash
# 🎰️ Serves a site folder on 6199 once the port is free and runs one slider case set: fallback-cases.sh <site> <2d|3d> <one|rapid|early> <runs> <out.jsonl>
cd "$(dirname "$0")" || exit 1
while lsof -nP -iTCP:6199 -sTCP:LISTEN >/dev/null || pgrep -f "(browser|cases)\.mjs" >/dev/null; do sleep 5; done
python3 -I site-serve.py "$1" 🗑️generated/graft/server.log 2>/dev/null & server=$!; trap "kill $server" EXIT; sleep 1
node fallback-cases.mjs "$2" "$3" "$4" "$5"
