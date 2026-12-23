#!/bin/zsh
# 🎟️ Runs one lane command under a memory grant; when the capacity gate gives none within WAIT seconds although at least FREE percent of memory is free, runs it natively (allowed fallback, two jobs). A native run the memory warden cancels (143) is repeated once under a grant without that time limit. Called by lowpoly-native.sh inside resource-guard.sh. Usage: lane-run.sh <granted.sh> <megabytes> <root> <work> <cargo> <verb> <jobs> <args...>   Env: WAIT=180, FREE=<percent> switches the native fallback on; it is off by default, because this host panicked on 2026-11-25 and the warden cancels ungranted Cargo
granted=$1; megabytes=$2; root=$3; work=$4; cargo=$5; verb=$6; jobs=$7; shift 7
free() { memory_pressure | tail -1 | grep -oE '[0-9]+'; }
stop() { local child; for child in $(pgrep -P $1); do stop $child; done; kill -TERM $1 2>/dev/null; }
build() { export SEMIO_WORKSPACE_ROOT=$root; cd "$work" && "$cargo" $verb -j "$@"; }
mark=$(mktemp -u)
under_grant() { zsh "$granted" $megabytes zsh -c 'touch "$1"; export SEMIO_WORKSPACE_ROOT=$2; cd "$3" && shift 3 && exec "$@"' lane "$mark" "$root" "$work" "$cargo" $verb -j $jobs "$@"; }
under_grant "$@" & run=$!
trap 'stop $run' TERM INT
for second in {1..${WAIT:-180}}; do [ -f "$mark" ] && break; kill -0 $run 2>/dev/null || break; sleep 1; done
while [ ! -f "$mark" ] && kill -0 $run 2>/dev/null && [ "$(free)" -lt ${FREE:-101} ]; do sleep 5; done
if [ -f "$mark" ] || ! kill -0 $run 2>/dev/null; then wait $run; code=$?; rm -f "$mark"; exit $code; fi
stop $run; wait $run 2>/dev/null
echo "[lane] no grant within ${WAIT:-180} s, $(free)% memory free: native run with 2 jobs"
(build 2 "$@") & run=$!; wait $run; code=$?
if [ $code -eq 143 ]; then echo "[lane] the memory warden cancelled the native run: repeating it under a grant"; rm -f "$mark"; under_grant "$@" & run=$!; wait $run; code=$?; fi
rm -f "$mark"; exit $code
