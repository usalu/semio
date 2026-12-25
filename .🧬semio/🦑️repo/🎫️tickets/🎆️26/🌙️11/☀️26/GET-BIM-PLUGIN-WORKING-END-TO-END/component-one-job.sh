#!/bin/sh
# usage: component-one-job.sh LOG SNAPSHOT_ROOT NAME
# Waits until the compile round in LOG has finished a unit or ended, stops that build, and starts it again with one compile job, so that no unit gives up its place behind a large one.
log=${1:?log} root=${2:?snapshot root} name=${3:?component name}
here=$(cd "$(dirname "$0")" && pwd)
from=$(wc -l <"$log")
until tail -n +"$((from + 1))" "$log" | grep -aqE '^\[native-build\] ([1-9][0-9]* unit\(s\) processed|prototype-00-lean prototype .*exit)'; do sleep 2; done
for script in $(pgrep -f "playground-cycle.sh component $root") $(pgrep -f "snapshot-build.sh $log"); do kill -TERM "$script" 2>/dev/null; done
for build in $(pgrep -f "components describe bim --snapshot-root $root"); do kill -INT "$build" 2>/dev/null; done
n=0
while pgrep -f "components describe bim --snapshot-root $root" >/dev/null; do n=$((n + 1)); [ $n = 30 ] && pkill -TERM -f "components describe bim --snapshot-root $root"; [ $n -ge 60 ] && { echo "the old build does not end"; exit 1; }; sleep 2; done
echo "[one-job] $(date +%T) old build ended, starting again with one job"
export CARGO_BUILD_JOBS=1 SEMIO_COMPILER_PARALLELISM=1 MIN_IMAGE_MIB="${MIN_IMAGE_MIB:-4096}"
exec sh "$here/playground-cycle.sh" component "$root" "$name"
