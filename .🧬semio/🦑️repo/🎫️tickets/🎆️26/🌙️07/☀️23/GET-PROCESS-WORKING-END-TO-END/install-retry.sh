#!/bin/sh
here="$(cd "$(dirname "$0")" && pwd)"
cd /Users/ueli/Documents/semio || exit 1
log="$here/🗑️generated/install-retry.log"
end=$(( $(date +%s) + 3600 ))
while [ "$(date +%s)" -lt "$end" ]; do
  echo "== $(date -u +%FT%TZ) test" >> "$log"
  repo --language=en cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-cli --lib doctor::probes::storage >> "$log" 2>&1 && break
  sleep 30
done
echo "== install" >> "$log"
until repo --language=en run repo-mcp:install >> "$log" 2>&1; do [ "$(date +%s)" -lt "$end" ] || { echo TIMEOUT >> "$log"; exit 1; }; sleep 30; done
echo INSTALLED >> "$log"
