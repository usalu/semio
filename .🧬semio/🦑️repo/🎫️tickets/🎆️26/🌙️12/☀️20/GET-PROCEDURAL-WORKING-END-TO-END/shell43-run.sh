#!/bin/bash
# 🔢️ Serves a site folder on 6199 and runs shell43-boots.mjs on it: shell43-run.sh <site> <out.jsonl> <runs> <route>...
cd "$(dirname "$0")" || exit 1
while lsof -nP -iTCP:6199 -sTCP:LISTEN >/dev/null; do sleep 5; done
python3 -I site-serve.py "$1" 🗑️generated/graft/server.log 2>/dev/null & server=$!; trap "kill $server" EXIT; sleep 1
shift; node shell43-boots.mjs "$@"
