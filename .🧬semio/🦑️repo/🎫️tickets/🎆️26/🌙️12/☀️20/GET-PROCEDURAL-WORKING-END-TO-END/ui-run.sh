#!/bin/bash
# 🖼️ Puts the patched 3D core of 🗑️generated/invariant-3d into a clone of the release trial (`ui-run.sh prepare`), or serves that clone and runs browser steps: `ui-run.sh <steps.json>`. Waits while port 6199 is taken.
cd "$(dirname "$0")" || exit 1; w=🗑️generated/ui-3d; site="${SITE:-$w/site}"
if [ "$1" = prepare ]; then mkdir -p "$w"; python3 -I "$w/prepare.py"; exit; fi
while lsof -i :6199 >/dev/null 2>&1; do sleep 10; done
python3 -I site-serve.py "$site" "$w/server.log" & server=$!; trap 'kill $server 2>/dev/null' EXIT; sleep 1
node site-browser.mjs "$1" 2>&1 | cut -c1-9000 | awk '!s[substr($0,6,120)]++' | grep -E "eval|TIMEOUT|pageerror|not seen|click failed|flow-extension|died" | cut -c1-9000 | head -30
