#!/bin/sh
# usage: component-next.sh OLD_ROOT NEW_ROOT NAME — waits until the build from OLD_ROOT has ended, removes its lane (units stay in the shared cache) and builds from NEW_ROOT.
here=$(cd "$(dirname "$0")" && pwd); old=$(basename "${1:?}") new=${2:?} name=${3:?}
while pgrep -f "(component-local\.sh|playground-cycle\.sh component|snapshot-build\.sh) .*$old" >/dev/null || pgrep -f "snapshot-root .*$old" >/dev/null; do sleep 5; done
log=$(ls -t "$here/🗑️generated"/components-*.log | head -1); grep -aqE '^\[snapshot-build\] attempt [0-9]+ ended 0' "$log" && { echo "[next] the old build is complete"; exit 0; }
for lane in "$HOME"/.l/3f08/x/*/m/u/l/*/semio-snapshot-root.json; do grep -q "$old" "$lane" 2>/dev/null && rm -rf "$(dirname "$lane")"; done
echo "[next] $(date +%T) starting $new"; exec sh "$here/component-local.sh" "$new" "$name"
