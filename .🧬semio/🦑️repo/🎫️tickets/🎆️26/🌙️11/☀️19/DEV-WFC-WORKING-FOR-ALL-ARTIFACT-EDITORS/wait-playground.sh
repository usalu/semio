#!/bin/sh
# 👀️ Waits until a playground serves, exits, traps in describe or reports a compiler error: wait-playground.sh <log> <variant>
L=$1; V=$2
while :; do
  U=$(grep -aoE "^\\[dev\\] serving $V .*at http://[0-9.:]+" "$L" | tail -1 | grep -oE 'http://[0-9.:]+')
  [ -n "$U" ] && [ "$(curl -s -o /dev/null -w '%{http_code}' -m 2 "$U")" = 200 ] && { echo "SERVING $U"; break; }
  pgrep -f "playground $V react" >/dev/null || { echo EXITED; break; }
  grep -aq 'guest trapped' "$L" && { echo TRAPPED; grep -a -A4 'guest trapped' "$L" | tail -5 | cut -c1-700; break; }
  grep -aqE '(^|[]:] )error\[E[0-9]+\]: ' "$L" && { sleep 30; echo COMPILE-ERROR; grep -aE -A2 '(^|[]:] )error\[E[0-9]+\]: ' "$L" | cut -c1-400 | head -40; break; }
  sleep 10
done
date
grep -av '^\[script\]\|"reason"' "$L" | tail -6 | cut -c1-400
