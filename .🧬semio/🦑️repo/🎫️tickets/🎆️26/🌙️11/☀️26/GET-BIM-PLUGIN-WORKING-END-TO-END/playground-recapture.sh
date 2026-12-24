#!/bin/sh
# usage: playground-recapture.sh KEPT_SNAPSHOT LIVE_LIST PLAYGROUND_LOG; captures KEPT's sources plus the listed live files (catalog, descriptor pair, fixes) and serves the editor from it
kept=${1:?kept snapshot root} list=${2:?live file list} log=${3:?absolute log path}
here=$(cd "$(dirname "$0")" && pwd)
cd /Users/ueli/Documents/semio || exit 1
capture="$log.capture"
KEPT=$kept LIVE=$list repo tools exec --light bun -- "$here/attempt70-recapture.ts" >"$capture" 2>&1
root=$(awk '/^\[capture\] root /{print $3}' "$capture")
[ -n "$root" ] || { echo "capture failed, see $capture"; exit 1; }
digest=$(python3 -I -c 'import json,sys;print(json.load(open(sys.argv[1]))["digest"])' "$root/.snapshot.json")
echo "snapshot $root digest $digest $(date '+%T')"
exec sh "$here/playground-snapshot.sh" "$digest" "$log"
