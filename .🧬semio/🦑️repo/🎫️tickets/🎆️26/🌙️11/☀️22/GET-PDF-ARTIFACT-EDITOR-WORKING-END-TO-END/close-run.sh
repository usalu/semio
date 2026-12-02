#!/bin/sh
# Usage: close-run.sh <manifest> <package> <log> [test filter]. Retries only the repo-tool "Internal error" failures of the shared build tool that other agents edit.
cd "$(git rev-parse --show-toplevel)" || exit 2
manifest=$1; package=$2; log=$3; shift 3
for attempt in 1 2 3 4 5 6 7 8; do
  SEMIO_SOURCE_SNAPSHOT_MODE=off SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --manifest-path "$manifest" -p "$package" -j3 "$@" 2>&1 | grep -v '^\[script\] {' > "$log"
  grep -q "^Internal error: \|Cannot find module\|^Unexpected error: lstat\|kept changing in all" "$log" || break
  echo "attempt $attempt hit a repo tool error, retrying" >> "$log.attempts"; sleep 180
done
echo DONE >> "$log"
