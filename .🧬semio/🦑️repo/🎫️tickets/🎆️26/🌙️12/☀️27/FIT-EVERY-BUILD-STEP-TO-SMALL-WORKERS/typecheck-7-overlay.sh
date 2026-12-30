#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off SEMIO_REPO_SELF_REINSTALL=off
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsmonitor GIT_CONFIG_VALUE_0=false
# 🧪️ typecheck-7-overlay.sh tests|typecheck: the files of typecheck-7-overlay-files.txt, or the whole typecheck file, on stage A in a real overlay, first in the hub queue (word of the main session). Run from the repository root.
D="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12"; T="$D/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; S="$HOME/.local/share/semio/typecheck-7-typescript-stage"; G="$T/🗑️generated/a"; mkdir -p "$G"
slot() { HUB_SLOT_FIRST=1 python3 "$D/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/hub-slot.py" lean-builds nice -n 10 repo --language=en stage test "$S" -- "$@"; }
if [ "$1" = tests ]; then
 old=$IFS; IFS='
'; set -- $(cat "$T/typecheck-7-overlay-files.txt"); IFS=$old
 slot "$@" > "$G/overlay-tests.log" 2>&1; echo "[a] $# test files exit $?"
else
 slot '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🧪️tests/🟦️.ts' > "$G/overlay-typecheck.log" 2>&1; echo "[a] typecheck file exit $?"
fi
