#!/bin/sh
# 🎟️ Runs a heavy command under a memory grant of the repository, asking up to eight times while the host refuses the grant; every other exit code is the command's own. Usage: sh <this file> <megabytes> <command> [args]
megabytes="$1"; shift
root="$(cd "$(dirname "$0")" && while [ ! -e CLAUDE.md ] && [ "$PWD" != / ]; do cd ..; done; pwd)"
started="$(mktemp -t granted)"
export SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}" SEMIO_REPO_SELF_REINSTALL=off GRANTED_MARK="$started" GRANTED_FOLDER="$PWD"
round=1
while [ "$round" -le 8 ]; do
  (cd "$root" && exec repo capacity run --memory="$megabytes" -- sh -c 'echo started > "$GRANTED_MARK"; cd "$GRANTED_FOLDER" && exec "$@"' granted "$@")
  code=$?
  [ -s "$started" ] && break
  echo "granted: no grant of $megabytes MB in round $round, asking again" >&2
  round=$((round + 1))
  sleep 15
done
rm -f "$started"
exit "$code"
