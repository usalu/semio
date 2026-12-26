#!/bin/sh
# usage: snapshot-build.sh LOG SNAPSHOT_ROOT
# DIRECT_BUN=<bun>: starts the script without the `repo` launcher, whose mesh check blocks while the fleet drive does not respond.
# Describes bim from a managed snapshot with the live checkout's tool, again after capacity exits, at most 20 times.
# Attempts follow each other at once: the lane pool holds a lane for 30 minutes after a run.
log=${1:?absolute log path} root=${2:?snapshot root}
here=$(cd "$(dirname "$0")" && pwd)
cd /Users/ueli/Documents/semio || exit 1
export SEMIO_LANGUAGE=en SEMIO_OFFLOAD_FLEET_SLOTS="${SEMIO_OFFLOAD_FLEET_SLOTS:-0}" SEMIO_BUILD_MODE=prototype
# The compiler and linker calls of the component crate are recorded beside the log, for component-collect.py.
python3 -I "$here/record-calls.py" "${log%.log}.calls" >>"${log%.log}.calls.log" 2>&1 &
recorder=$!
trap 'kill "$recorder" 2>/dev/null' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
attempt=0
while :; do
  attempt=$((attempt + 1))
  start=$(wc -l 2>/dev/null <"$log" || echo 0)
  echo "[snapshot-build] attempt $attempt $(date '+%T') free $(df -g . | awk 'NR==2{print $4}') GiB root $root" >>"$log"
  if [ -n "${DIRECT_BUN:-}" ]; then "$DIRECT_BUN" ./📜️script.ts components describe bim --snapshot-root "$root" >>"$log" 2>&1
  else repo ./📜️script.ts components describe bim --snapshot-root "$root" >>"$log" 2>&1; fi
  code=$?
  echo "[snapshot-build] attempt $attempt ended $code $(date '+%T')" >>"$log"
  [ $code -eq 0 ] && break
  case $code in
    75 | 143 | 137) ;;
    *) tail -n +"$((start + 1))" "$log" | grep -qE 'ComponentGrowthUnattainableErrorV1|ResourceLoanDeadlineExhausted:|ended by SIGTERM \(exit 143\)' || break ;;
  esac
  [ $attempt -ge 20 ] && break
  [ "$(df -g . | awk 'NR==2{print $4}')" -ge 16 ] || { echo "[snapshot-build] stopped: under 16 GiB free" >>"$log"; break; }
  sleep 60
done
exit $code
