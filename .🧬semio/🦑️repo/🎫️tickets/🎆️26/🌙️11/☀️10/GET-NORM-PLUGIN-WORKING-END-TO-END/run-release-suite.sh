#!/bin/sh
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$ticket/../../../../../../.." && pwd)
cd "$root" || exit 1
export SEMIO_AGENT=norm-release
unset SEMIO_AGENT_SESSION
g="$ticket/🗑️generated"; port=6053
v="$g/release-verdicts.txt"; log="$g/release-suite.log"; : > "$log"
SEMIO_TECH_PLAY_SCOPE=standards SEMIO_TECH_PLAY_PORT=$port SEMIO_OFFLOAD=never NORM_PLAY_REPLAY_SOURCE="$(cat "$g/release-snapshot.path")" NORM_PLAY_REPLAY_PROFILE=release NORM_PLAY_REPLAY_COHORT=full \
 repo capacity run --memory=768 --cpu=1 --operation=interactive-service -- repo "$ticket/serve-play-native.ts" > "$g/release-server.log" 2>&1 &
server=$!
echo $server > "$g/release-server.pid"
n=0; until curl -s -o /dev/null --max-time 5 "http://127.0.0.1:$port/"; do n=$((n+1)); kill -0 $server 2>/dev/null || n=99999; [ $n -gt 2160 ] && { echo "release-server never came up at $(date +%T)" >> "$v"; exit 1; }; sleep 5; done
echo "release-server up at $(date +%T)" >> "$v"
suite="✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️.ts"
for batch in din4108,din16798,din18599,en1990,en1991 en1992,en1993,en1994,en1995,en1996 en1997,en1998,en1999,iso16757,vdi3805; do
  n=0; rc=1
  while [ $rc -ne 0 ] && [ $n -lt 3 ]; do
    n=$((n+1)); echo "== batch $batch attempt $n" >> "$log"
    PLAYWRIGHT_BASE_URL="http://127.0.0.1:$port" NORM_ROUTE_IDS=$batch repo test-file "$suite" >> "$log" 2>&1; rc=$?
    tail -40 "$log" | grep -q "NOT RUN\|INCOMPLETE" && rc=1
    echo "release batch $batch attempt $n exit=$rc at $(date +%T)" >> "$v"
  done
done
PLAYWRIGHT_BASE_URL="http://127.0.0.1:$port" repo capacity run --memory=2048 --cpu=1 -- repo tools exec --light bun -- "$ticket/verify-en1992-joint-browser.mjs" > "$g/release-joint.log" 2>&1
echo "release joint exit=$? at $(date +%T)" >> "$v"
echo "release-suite done at $(date +%T)" >> "$v"
