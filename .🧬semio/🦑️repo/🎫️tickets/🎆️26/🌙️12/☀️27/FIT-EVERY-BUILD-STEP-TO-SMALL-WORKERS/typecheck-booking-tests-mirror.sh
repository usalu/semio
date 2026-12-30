#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off SEMIO_REPO_SELF_REINSTALL=off
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsmonitor GIT_CONFIG_VALUE_0=false
# 🧪️ typecheck-booking-tests-mirror.sh: the land-gate and command tests stage A had (without edit-health) on the booking stage, one file after the other on a linked mirror under bounded.py. Run from the repository root.
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"
list=$(grep -v -e edit-health -e native-program "$T/typecheck-7-overlay-files.txt")
IFS='
'
BOUNDED_MEMORY=1024 "$T/bounded-stage-test.sh" typecheck-booking-follows-the-size-stage $list
