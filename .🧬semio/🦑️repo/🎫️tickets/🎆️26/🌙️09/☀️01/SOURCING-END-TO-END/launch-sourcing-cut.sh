#!/usr/bin/env bash
# 🚀️ Launches Sourcing dev on a sealed source cut once the shared root script loads; retries transient live-tree inconsistencies before the cut is sealed.
set -u
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
G="$(dirname "$0")/🗑️generated"; mkdir -p "$G"
name="$1"; attempts="${2:-20}"
for attempt in $(seq 1 "$attempts"); do
  until timeout 90 repo ./📜️script.ts --help >/dev/null 2>&1; do sleep 15; done
  log="$G/$name-$attempt.log"; date +%s > "$G/$name-$attempt.start"
  SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype repo ./📜️script.ts dev playground sourcing react prototype --source-cut > "$log" 2>&1 < /dev/null &
  echo $! > "$G/$name-$attempt.pid"; wait $!; status=$?
  echo "$status" > "$G/$name-$attempt.exit"
  [ "$status" = 75 ] || grep -qE "Root command loaders must match|Prepared member roster changed|Prepared configuration changed|has no manifest|Duplicate Cargo workspace members|stamps moved again|edited by another process|failed to load source for dependency" "$log" || exit "$status"
  sleep 20
done
