#!/bin/zsh
# usage: next-binary-run.sh <log file> <command...>; through hub-slot.py only. Sandboxed (no-publish.sb), starts only with 28 GiB free, stops below FLOOR_GIB (16) or after 45 minutes, and with MAX_BEAT=<seconds> also as soon as the last beat of this machine's sync is older.
set -u; LOG=$1; shift; T=${0:A:h}; cd /Users/ueli/Documents/semio || exit 2
export SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
[[ -n ${QUICK-} ]] && unset SEMIO_REPO_CHANGES
free() { df -k /System/Volumes/Data | awk 'END{print int($4/1048576)}'; }
beat() { [[ -z ${MAX_BEAT-} ]] && echo 0 || python3 -I "$T/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/sync_age.py" | awk '{print int($2)}'; }
(( $(free) >= ${FLOOR_GIB:-30} && $(free) >= 28 )) || { echo "not started: $(free) GiB free, under 28 or under the floor"; exit 3; }
sandbox-exec -f "$T/no-publish.sb" "$@" > "$LOG" 2>&1 & child=$!; SECONDS=0
while kill -0 $child 2>/dev/null; do
 b=$(beat)
 if (( $(free) < ${FLOOR_GIB:-16} || SECONDS > ${CAP_SECONDS:-2700} || b > ${MAX_BEAT:-0} )); then echo "stopped: $(free) GiB free, last beat $b s ago, after $SECONDS s"; pkill -TERM -P $child; kill -TERM $child; wait $child; exit 3; fi
 sleep 5
done
wait $child; code=$?; echo "exit $code after $SECONDS s, $(free) GiB free"; grep -E "^test result|^test .*FAILED$|^error|panicked at|Running " "$LOG" | tail -60; exit $code
