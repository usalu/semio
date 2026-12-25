#!/bin/sh
# 🐜️ Rest of a held compile turn on a Mac short of memory: compiles the reopen laws, then the trace release, each with one compiler under a 1500 MB capacity grant, asking up to four times when the host refuses. A trace release that started and failed is put back. Usage (repo root): sh <this file> [trace]   with trace: only the trace release
ticket="$(cd "$(dirname "$0")" && pwd)"
generated="$ticket/🗑️generated"
export SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off SEMIO_TICKET_BUILD_LOCKED=1 CARGO_BUILD_JOBS=1 LC_ALL=en_US.UTF-8
compile() {
  round=1
  while [ "$round" -le 4 ]; do
    [ -e "$generated/turn-tools" ] || { echo "$1: the turn is over"; return 3; }
    echo "$1 attempt $round $(date +%T)"
    repo capacity run --memory=1500 -- sh "$2" build > "$3" 2>&1
    code=$?
    echo "$1 attempt $round exit $code $(date +%T)"
    [ "$code" -eq 0 ] && return 0
    grep -qE '^check: ' "$3" && return "$code"
    round=$((round + 1))
    sleep 15
  done
  return 75
}
reopen=0
if [ "$1" != trace ]; then compile reopen "$ticket/🐍️reopen-retire-build.sh" "$generated/reopen-again.log"; reopen=$?; fi
compile trace "$ticket/🐍️trace-retire-build.sh" "$generated/trace-retire-build.log"
trace=$?
if [ "$trace" -ne 0 ] && grep -qE '^check: ' "$generated/trace-retire-build.log"; then sh "$ticket/🐍️trace-retire-build.sh" restore; fi
echo "finished: reopen $reopen, trace $trace $(date +%T)"
[ "$reopen" -eq 0 ] && [ "$trace" -eq 0 ]
