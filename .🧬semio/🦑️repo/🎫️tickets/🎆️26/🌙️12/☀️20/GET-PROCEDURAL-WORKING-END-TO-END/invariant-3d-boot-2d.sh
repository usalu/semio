#!/bin/bash
# 🚀️ Serves the instrumented copy on 6199, boots the 3D editor once and records every console line: invariant-3d-boot.sh <log-name> [seconds]
cd "$(dirname "$0")" || exit 1; g=🗑️generated/invariant-3d
printf '{"steps":[{"goto":"http://127.0.0.1:6199/#/generation2d"},{"wait":%s},{"shot":"%s/%s.png"},{"eval":"document.body.innerText.slice(0,4000)"}]}' "${2:-45}" "$g" "$1" > "$g/steps.json"
for i in $(seq 1 100); do
  if ! lsof -nP -iTCP:6199 -sTCP:LISTEN >/dev/null && ! pgrep -f "site-browser.mjs" >/dev/null; then
    python3 -I site-serve.py "$g/site" "$g/server.log" 2>/dev/null & server=$!; sleep 1; kill -0 $server 2>/dev/null && break
  fi; server=; sleep 5
done
[ -n "$server" ] || { echo "port 6199 stays busy"; exit 1; }
trap 'kill $server 2>/dev/null' EXIT
node panic-2d-browser.mjs "$g/steps.json" "$g/$1.log"
