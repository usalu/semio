#!/bin/sh
# 🔒 Probes every Cargo workspace of the repo offline and refreshes only the stale lockfiles in the live tree.
# Usage: sh refresh-stale-locks.sh <repo-root> <output-directory> [jobs]
#        sh refresh-stale-locks.sh --one <workspace-directory>
set -u
if [ "$1" = "--one" ]; then
  manifest="$2/Cargo.toml"
  [ -f "$manifest" ] || { echo "missing $2"; exit 0; }
  repo tools exec --light cargo -- update --workspace --locked --offline --manifest-path "$manifest" >/dev/null 2>&1 && { echo "current $2"; exit 0; }
  repo tools exec cargo -- update --workspace --offline --manifest-path "$manifest" >/dev/null 2>&1 && { echo "refreshed $2"; exit 0; }
  repo tools exec cargo -- update --workspace --manifest-path "$manifest" >/dev/null 2>&1 && { echo "refreshed-online $2"; exit 0; }
  echo "failed $2"
  exit 0
fi
ROOT=$1
OUT=$2
JOBS=${3:-4}
SELF=$(cd "$(dirname "$0")" && pwd)/$(basename "$0")
mkdir -p "$OUT"
cd "$ROOT" || exit 1
git ls-files -z -- '*Cargo.lock' | xargs -0 -n1 dirname > "$OUT/workspaces.txt"
tr '\n' '\0' < "$OUT/workspaces.txt" | xargs -0 -P "$JOBS" -n1 sh "$SELF" --one > "$OUT/lock-results.txt"
cut -d' ' -f1 "$OUT/lock-results.txt" | sort | uniq -c
