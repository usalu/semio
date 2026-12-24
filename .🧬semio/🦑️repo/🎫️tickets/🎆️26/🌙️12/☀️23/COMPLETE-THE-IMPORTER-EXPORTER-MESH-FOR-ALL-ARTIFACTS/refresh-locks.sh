#!/bin/bash
# Regenerates every stale Cargo.lock offline in a stage, checks the stage and lands every lock that could be regenerated; exits non-zero when some could not. Coordinator only, one run at a time.
cd "$(dirname "$0")" && T="$PWD" && cd "$(git rev-parse --show-toplevel)" || exit 1
lock="$T/🗑️generated/locks.running"; mkdir -p "$T/🗑️generated"
mkdir "$lock" 2>/dev/null || { echo "already running"; exit 75; }
trap 'rmdir "$lock"' EXIT
stage="$T/🗑️generated/locks-$(date +%H%M%S)"
export SEMIO_LANGUAGE=en
repo land checkout "$stage" "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/Cargo.lock" || exit 1
repo stage lock "$stage" --stale; verdict=$?
repo land check "$stage" &&
repo land "$stage" --rebase --title="Refresh stale Cargo locks after importer and exporter dependencies" || exit 1
exit "$verdict"
