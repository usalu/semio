#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off SEMIO_REPO_SELF_REINSTALL=off
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsmonitor GIT_CONFIG_VALUE_0=false
# 🧪️ typecheck-booking-tests.sh: the land-gate and command tests stage A had (without edit-health) on the booking stage in a real overlay, then the whole typecheck file; one hub slot after the other. Run from the repository root.
D="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12"; T="$D/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; S="$HOME/.local/share/semio/typecheck-booking-follows-the-size-stage"; G="$T/🗑️generated/size-tests"; mkdir -p "$G"
slot() { python3 "$D/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/hub-slot.py" lean-builds nice -n 10 repo --language=en stage test "$S" -- "$@"; }
old=$IFS; IFS='
'; set -- $(grep -v edit-health "$T/typecheck-7-overlay-files.txt"); IFS=$old
slot "$@" > "$G/gate-command.log" 2>&1; echo "[size] $# files exit $?"
slot '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🧪️tests/🟦️.ts' > "$G/typecheck-file.log" 2>&1; echo "[size] typecheck file exit $?"
