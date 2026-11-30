#!/usr/bin/env bash
T="/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END"
cd /home/deck/semio
export SEMIO_NATIVE_LANE=3d SEMIO_NATIVE_REFRESH_LOCK=1 SEMIO_NATIVE_CARGO_JOBS=1
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER="timeout 600"
log="$T/🗑️generated/$1"; shift
repo capacity run --memory=3500 -- timeout 14000 bash "$T/current-native-tests.sh" "🧊️3d" -p semio-s-artifact-puzzle-3d-editor "$@" > "$log" 2>&1
echo "RC:$?" >> "$log"
