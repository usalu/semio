#!/bin/bash
# 🚀️ Serves the release trial on 6199, boots one editor in a headless Chromium, prints distinct messages, quits both. Usage: boot.sh <generation2d|generation3d> [seconds]
cd "$(dirname "$0")" || exit 1; mkdir -p 🗑️generated/shots; v="$1"; s="${2:-60}"
printf '{"viewport":{"width":1440,"height":900},"steps":[{"goto":"http://127.0.0.1:6199/#/%s"},{"wait":%s},{"shot":"🗑️generated/shots/%s.png"}]}' "$v" "$s" "$v" > "🗑️generated/boot-$v.json"
python3 -I site-serve.py 🗑️generated/site-trial-release "🗑️generated/serve-$v.log" & server=$!; trap 'kill $server 2>/dev/null' EXIT; sleep 1
node site-browser.mjs "🗑️generated/boot-$v.json" 2>&1 | cut -c1-420 | awk '!s[substr($0,6,120)]++' | head -30; grep -h 'STATUS [45]' "🗑️generated/serve-$v.log" | sort | uniq -c | head -5
