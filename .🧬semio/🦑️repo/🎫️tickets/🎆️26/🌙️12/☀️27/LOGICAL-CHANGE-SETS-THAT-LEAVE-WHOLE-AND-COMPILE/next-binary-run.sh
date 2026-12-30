#!/bin/zsh
# usage: next-binary-run.sh <log file> <command...>; through hub-slot.py only. Sandboxed (no-publish.sb), starts only with 30 GiB free, stops below 16 GiB or after 45 minutes.
set -u; LOG=$1; shift; T=${0:A:h}; cd /Users/ueli/Documents/semio || exit 2
export SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
[[ -n ${QUICK-} ]] && unset SEMIO_REPO_CHANGES
free() { df -k /System/Volumes/Data | awk 'END{print int($4/1048576)}'; }
(( $(free) >= 30 )) || { echo "not started: less than 30 GiB free"; exit 3; }
sandbox-exec -f "$T/no-publish.sb" "$@" > "$LOG" 2>&1 & child=$!; SECONDS=0
while kill -0 $child 2>/dev/null; do
 if (( $(free) < 16 || SECONDS > ${CAP_SECONDS:-2700} )); then echo "stopped: $(free) GiB free after $SECONDS s"; pkill -TERM -P $child; kill -TERM $child; wait $child; exit 3; fi
 sleep 5
done
wait $child; code=$?; echo "exit $code after $SECONDS s, $(free) GiB free"; grep -E "^test result|^test .*FAILED$|^error|panicked at|Running " "$LOG" | tail -60; exit $code
