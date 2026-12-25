#!/bin/sh
# ⏭️ Second half of a held compile turn: waits for the reopen build (log $1), then the engine tests and the trace release, each under a capacity grant of the repository so that the memory warden knows them. Usage (repo root): sh <this file> <reopen build log>
ticket="$(cd "$(dirname "$0")" && pwd)"
generated="$ticket/🗑️generated"
export SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off SEMIO_TICKET_BUILD_LOCKED=1 LC_ALL=en_US.UTF-8
until grep -q '^reopen build exit' "$1"; do sleep 3; done
grep '^reopen build exit' "$1"
[ -e "$generated/turn-tools" ] || { echo "the turn is over, nothing started"; exit 3; }
echo "engine $(date +%T)"
repo capacity run --memory=3000 -- sh "$generated/engine-build.sh" "$generated/engine-round-3" > "$generated/engine-round-3.log" 2>&1
echo "engine exit $? $(date +%T): $(grep -m1 'build rc' "$generated/engine-round-3.log")"
[ -e "$generated/turn-tools" ] || { echo "the turn is over, trace release not built"; exit 3; }
echo "trace $(date +%T)"
repo capacity run --memory=3000 -- sh "$ticket/🐍️trace-retire-build.sh" build > "$generated/trace-retire-build.log" 2>&1
echo "trace exit $? $(date +%T)"
