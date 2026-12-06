#!/bin/sh
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$ticket/../../../../../../.." && pwd)
cd "$root" || exit 1
export SEMIO_AGENT=norm-integration
port=6043
log="$ticket/integration-suite.log"
: > "$log"
SEMIO_TECH_PLAY_SCOPE=standards SEMIO_TECH_PLAY_PORT=$port SEMIO_OFFLOAD=never \
 repo capacity run --memory=768 --cpu=1 --operation=interactive-service -- repo "$ticket/serve-play-native.ts" > "$ticket/integration-server.log" 2>&1 &
server=$!
n=0; until curl -s -o /dev/null --max-time 5 "http://127.0.0.1:$port/"; do n=$((n+1)); [ $n -gt 2160 ] && { echo "server never came up" >> "$log"; echo "integration-suite exit=server at $(date +%T)" >> "$ticket/integration-verdicts.txt"; kill $server; exit 1; }; sleep 5; done
rc=0
suite="✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️.ts"
for batch in din4108,din16798,din18599,en1990,en1991 en1992,en1993,en1994,en1995,en1996 en1997,en1998,en1999,iso16757,vdi3805; do
  echo "== batch $batch" >> "$log"
  PLAYWRIGHT_BASE_URL="http://127.0.0.1:$port" NORM_ROUTE_IDS=$batch repo test-file "$suite" >> "$log" 2>&1 || rc=1
  echo "batch $batch exit=$rc" >> "$ticket/integration-verdicts.txt"
done
echo "== joint" >> "$log"
PLAYWRIGHT_BASE_URL="http://127.0.0.1:$port" repo tools exec --light bun -- "$ticket/verify-en1992-joint-browser.mjs" >> "$log" 2>&1 || rc=1
echo "integration-suite exit=$rc at $(date +%T)" >> "$ticket/integration-verdicts.txt"
