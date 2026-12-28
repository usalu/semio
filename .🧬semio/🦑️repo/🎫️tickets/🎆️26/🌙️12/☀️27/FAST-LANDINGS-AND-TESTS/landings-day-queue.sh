#!/bin/bash
# landings-day-stage, the queued part. RUN THIS ONLY ONCE b7-2-source-stage IS LIVE: the long land test file and `repo stage typecheck` judge the stage against the live tree.
# The stage holds nine parts. overlay-2-stage (overlay speed, package lists, slot retirement) is absorbed as the ninth: do not land or queue it on its own; overlay-2-queue.sh is obsolete.
# Third step, before the stage lands: one run of the three checks of the live tree. A gap it reports would end every landing, so read it first.
HERE="$(cd "$(dirname "$0")" && pwd)"
export SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1 SEMIO_LANGUAGE=en
# The repo pins its own Bun; the one of the shell is older and drops calls to a function named `declare`, which turns green tests red.
BUN="$(ls -t "$HOME/Library/Caches/semio/runtimes/bun/"*/bun | head -1)"
COPY="$HOME/.l/fl-day"
STAGE="$HOME/.local/share/semio/landings-day-stage"
LAND='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧪️tests/🟦️.ts'
LOGS="$HERE/🗑️generated/landings-day-logs"; mkdir -p "$LOGS"
for mode in day below; do nice -n 10 python3 -I "$HERE/copy-landings-day.py" "$COPY/$mode" "$mode" || exit 9; done
# bounded <seconds> <directory> <log> <command...>: ended by its own pid when the bound passes.
bounded() {
  local seconds=$1 directory=$2 log=$3; shift 3
  (cd "$directory" && exec nice -n 10 "$@" >"$log" 2>&1) &
  local pid=$!
  (sleep "$seconds"; kill "$pid" 2>/dev/null; sleep 10; kill -9 "$pid" 2>/dev/null) >/dev/null 2>&1 &
  local watch=$!
  wait "$pid"; local code=$?
  pkill -P "$watch" 2>/dev/null; kill "$watch" 2>/dev/null
  return $code
}
bounded 900 "$COPY/day" "$LOGS/land-day.log" "$BUN" test --timeout 300000 "./$LAND"
code=$?; echo "land tests with the stage exit $code ($LOGS/land-day.log)"; grep -E '^\(fail\)|^ +[0-9]+ (pass|fail)$' "$LOGS/land-day.log"
if [ $code -ne 0 ]; then
  bounded 900 "$COPY/below" "$LOGS/land-below.log" "$BUN" test --timeout 300000 "./$LAND"
  echo "land tests without the stage exit $? ($LOGS/land-below.log)"; grep -E '^\(fail\)|^ +[0-9]+ (pass|fail)$' "$LOGS/land-below.log"
fi
bounded 1800 "/Users/ueli/Documents/semio" "$LOGS/typecheck.log" repo stage typecheck "$STAGE" --language en
echo "repo stage typecheck exit $? ($LOGS/typecheck.log)"; tail -30 "$LOGS/typecheck.log"
bounded 600 "$COPY/day" "$LOGS/live-gaps.log" "$BUN" "$HERE/measure-live-gaps.ts" "$COPY/day" /Users/ueli/Documents/semio
echo "live checks exit $? ($LOGS/live-gaps.log)"; cat "$LOGS/live-gaps.log"
