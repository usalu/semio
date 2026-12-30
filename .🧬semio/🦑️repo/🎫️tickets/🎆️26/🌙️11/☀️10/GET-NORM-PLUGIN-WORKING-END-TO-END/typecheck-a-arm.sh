#!/bin/sh
# Waits in the queue output $1 for a line matching $3 after the line matching $2, and for no cargo test or build process; then syncs the copy and runs typecheck-a.ts once. It gives up compiling-wise 8 minutes after the trigger.
cd "$(dirname "$0")" && T=$PWD && cd /Users/ueli/Documents/semio || exit 1
until awk -v from="$2" -v at="$3" '$0 ~ from { seen = 1; next } seen && $0 ~ at { found = 1 } END { exit !found }' "$1" && ! pgrep -f 'bin/cargo (test|build)' >/dev/null && ! pgrep -f 'typecheck-a.ts' >/dev/null; do sleep 10; done
echo "$(date +%T) second type check of group A"
exec "$(echo "$HOME"/Library/Caches/semio/runtimes/bun/90987a*/bun)" "$T/typecheck-a.ts" --sync --start-by="$(date -v+8M +%H:%M)"
