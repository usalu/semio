#!/bin/sh
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$ticket/../../../../../../.." && pwd)
cd "$root" || exit 1
export SEMIO_AGENT=norm-release
unset SEMIO_AGENT_SESSION
g="$ticket/🗑️generated"; port=6053
v="$g/release-verdicts.txt"; log="$g/release-suite.log"; : > "$log"
snapshot=$(cat "$g/release-snapshot.path") || exit 1
[ -d "$snapshot" ] || exit 1
if [ "${RELEASE_GROUPED_BROWSER:-0}" = 1 ]; then
  SEMIO_TECH_PLAY_PORT=$port SEMIO_OFFLOAD=never repo capacity run --memory=1792 --cpu=2 -- repo "$ticket/run-grouped-norm-replay.ts" "$snapshot" full "$port" > "$log" 2>&1 &
  grouped=$!
  trap 'kill -TERM "$grouped" 2>/dev/null; wait "$grouped"; exit 130' INT
  trap 'kill -TERM "$grouped" 2>/dev/null; wait "$grouped"; exit 143' TERM
  wait "$grouped"
  rc=$?
  echo "release-suite grouped done exit=$rc at $(date +%T)" >> "$v"
  exit "$rc"
fi
SEMIO_TECH_PLAY_SCOPE=standards SEMIO_TECH_PLAY_PORT=$port SEMIO_OFFLOAD=never NORM_PLAY_REPLAY_SOURCE="$snapshot" NORM_PLAY_REPLAY_PROFILE=release NORM_PLAY_REPLAY_COHORT=full \
 repo capacity run --memory=768 --cpu=1 --operation=interactive-service -- repo "$ticket/serve-play-native.ts" > "$g/release-server.log" 2>&1 &
server=$!
echo $server > "$g/release-server.pid"
cleanup() {
  result=$?
  trap - EXIT INT TERM
  if ! "$ticket/stop-release-server.sh" "$server" >> "$v" 2>&1 && [ "$result" -eq 0 ]; then
    result=1
  fi
  exit "$result"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
origin="http://127.0.0.1:$port/"
n=0
until grep -Fxq "Standards replay listening on $origin" "$g/release-server.log" &&
      curl -fs -o /dev/null --max-time 5 "$origin"; do
  n=$((n+1))
  if ! kill -0 "$server" 2>/dev/null || [ "$n" -gt 2160 ]; then
    echo "release-server never came up at $(date +%T)" >> "$v"
    exit 1
  fi
  sleep 5
done
echo "release-server up at $(date +%T)" >> "$v"
suite="✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️.ts"
failed=0
for batch in din4108,din16798,din18599,en1990,en1991 en1992,en1993,en1994,en1995,en1996 en1997,en1998,en1999,iso16757,vdi3805; do
  n=0; rc=1
  while [ $rc -ne 0 ] && [ $n -lt 3 ]; do
    n=$((n+1)); echo "== batch $batch attempt $n" >> "$log"
    result="$g/release-batch.log"
    PLAYWRIGHT_BASE_URL="http://127.0.0.1:$port" NORM_ROUTE_IDS=$batch repo capacity run --memory=2048 --cpu=1 -- repo tools exec --light bun -- test "./$suite" > "$result" 2>&1; rc=$?
    cat "$result" >> "$log"
    if [ "$(grep -c '^(pass) the .* route loads, draws' "$result")" -ne 5 ]; then rc=1; fi
    case ",$batch," in
      *,en1992,*)
        if ! grep -q '^(pass) the EN 1992 remedy applies and undoes' "$result"; then rc=1; fi
        ;;
    esac
    echo "release batch $batch attempt $n exit=$rc at $(date +%T)" >> "$v"
  done
  [ "$rc" -eq 0 ] || failed=1
done
echo "release-suite done exit=$failed at $(date +%T)" >> "$v"
exit "$failed"