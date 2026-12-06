#!/bin/sh
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$ticket/../../../../../../.." && pwd)
cd "$root" || exit 1
export SEMIO_AGENT=norm-integration
while pgrep -f run-integration-suite.sh >/dev/null; do sleep 15; done
suite="✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️.ts"
log="$ticket/integration-retry.log"
: > "$log"
for batch in din4108,din16798,din18599,en1990,en1991 en1992,en1993,en1994,en1995,en1996 en1997,en1998,en1999,iso16757,vdi3805; do
  if awk -v b="== batch $batch" '$0==b{f=1;next} /^== /{f=0} f&&/NOT RUN|INCOMPLETE/{n=1} END{exit !n}' "$ticket/integration-suite.log" || ! grep -q "^== batch $batch" "$ticket/integration-suite.log"; then
    n=0; rc=1
    while [ $rc -ne 0 ] && [ $n -lt 4 ]; do
      n=$((n+1)); echo "== retry $batch attempt $n" >> "$log"
      PLAYWRIGHT_BASE_URL=http://127.0.0.1:6043 NORM_ROUTE_IDS=$batch repo test-file "$suite" >> "$log" 2>&1; rc=$?
      grep -q "INCOMPLETE" "$log" && tail -5 "$log" | grep -q "INCOMPLETE" && rc=1
    done
    echo "retry batch $batch exit=$rc after $n attempt(s) at $(date +%T)" >> "$ticket/integration-verdicts.txt"
  fi
done
if ! grep -q "^integration-suite exit=0" "$ticket/integration-verdicts.txt"; then
  echo "== joint" >> "$log"
  PLAYWRIGHT_BASE_URL=http://127.0.0.1:6043 repo tools exec --light bun -- "$ticket/verify-en1992-joint-browser.mjs" >> "$log" 2>&1
  echo "retry joint exit=$? at $(date +%T)" >> "$ticket/integration-verdicts.txt"
fi
echo "retry-integration done at $(date +%T)" >> "$ticket/integration-verdicts.txt"
