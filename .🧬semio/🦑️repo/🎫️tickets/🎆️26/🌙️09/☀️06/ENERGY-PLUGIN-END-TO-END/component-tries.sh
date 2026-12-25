#!/bin/sh
# usage: component-tries.sh SNAPSHOT_ROOT NAME LANE [TRIES] — starts the component build in our warm lane and, the moment a large energy crate is refused its memory, ends
# the whole chain (so that nothing else uses up the image) and starts again. Stops when the chain ends by itself, after TRIES refusals, or when the build left the lane.
here=$(cd "$(dirname "$0")" && pwd); root=${1:?} name=${2:?} lane=${3:?} tries=${4:-5}
lanes=/Users/ueli/.l/3f08/x/p-16c1dec9/m/u/l
tree() { echo "$1"; for c in $(pgrep -P "$1"); do tree "$c"; done; }
n=0
while [ $n -lt "$tries" ]; do
  n=$((n + 1)); before=$(ls -t "$here/🗑️generated"/components-*.log | head -1)
  echo "[tries] $n starts $(date +%T)"
  sh "$here/component-start.sh" "$root" "$name" none none & pid=$!
  refused=
  while kill -0 $pid 2>/dev/null; do
    sleep 5
    other=$(ls "$lanes" | grep -vx -e d -e "$lane")
    [ -n "$other" ] && { echo "[tries] another lane appeared: $other $(date +%T)"; refused=lane; break; }
    log=$(ls -t "$here/🗑️generated"/components-*.log | head -1)
    [ "$log" = "$before" ] && continue
    refused=$(grep -a 'grant growth was cancelled' "$log" | grep -aoE 'semio_s_artifact_energy_model_(mutations|snapshot_state|snapshot)\b' | head -1)
    [ -n "$refused" ] && break
  done
  [ -n "$refused" ] || { wait $pid; echo "[tries] the chain ended by itself $(date +%T)"; exit 0; }
  all=$(tree $pid); kill -TERM $all 2>/dev/null; sleep 8; kill -TERM $all 2>/dev/null
  echo "[tries] $n ended $(date +%T): $refused; image $(df -m "$lanes" | awk 'NR==2{print $4}') MiB free"
  [ "$refused" = lane ] && exit 3
done
echo "[tries] $tries tries used up $(date +%T)"; exit 1
