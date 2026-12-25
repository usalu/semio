#!/bin/sh
# 🪜️ Runs one release stage script inside the frozen copy without the graph planner: copy-step.sh <log-name> <folder relative to the copy> <repo arguments>...
here=$(cd "$(dirname "$0")" && pwd -P); APP=${APP:-/private/tmp/claude-501/flowapp}; L="$here/🗑️generated/site/$1.log"; D="$APP/$2"; shift 2
cd "$D" || exit 2
for name in $(env | sed -n 's/^\(SEMIO_[A-Z0-9_]*\)=.*/\1/p;s/^\(NX_[A-Z0-9_]*\)=.*/\1/p;s/^\(CARGO_[A-Z0-9_]*\)=.*/\1/p'); do unset "$name"; done
export SEMIO_WORKSPACE_ROOT="$APP" SEMIO_LANGUAGE=en SEMIO_OWNER_POOL=off SEMIO_BUILD_SERVICE=off SEMIO_BUILD_MODE=release SEMIO_REMOTE_CACHE_UPLOAD=false
echo "START $(date '+%H:%M:%S') $*" > "$L"; repo "$@" >> "$L" 2>&1; code=$?; echo "EXIT $code $(date '+%H:%M:%S')" >> "$L"; exit $code
