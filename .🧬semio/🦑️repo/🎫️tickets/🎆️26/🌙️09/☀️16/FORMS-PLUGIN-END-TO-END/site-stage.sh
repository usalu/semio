#!/bin/sh
# 🪜️ Runs one release stage script of the Forms frozen copy without the graph planner: site-stage.sh <log-name> <folder relative to the copy> <script> [arguments]...
here=$(cd "$(dirname "$0")" && pwd -P); APP=${APP:-/private/tmp/claude-501/formsapp}; L="$here/🗑️generated/site/$1.log"; shift
mkdir -p "$(dirname "$L")"; cd "$APP" || exit 2
for name in $(env | sed -n 's/^\(SEMIO_[A-Z0-9_]*\)=.*/\1/p;s/^\(NX_[A-Z0-9_]*\)=.*/\1/p;s/^\(CARGO_[A-Z0-9_]*\)=.*/\1/p'); do [ "$name" = SEMIO_SITE_ENGINES ] || [ "$name" = SEMIO_WASM_OPT ] || unset "$name"; done
export APP SEMIO_WORKSPACE_ROOT="$APP" SEMIO_VITE_HMR=0 SEMIO_LANGUAGE=en SEMIO_OWNER_POOL=off SEMIO_BUILD_SERVICE=off SEMIO_BUILD_MODE=release SEMIO_REMOTE_CACHE_UPLOAD=false
echo "START $(date '+%H:%M:%S') $*" > "$L"; repo "$here/site-stage.ts" "$@" >> "$L" 2>&1; code=$?; echo "EXIT $code $(date '+%H:%M:%S')" >> "$L"; exit $code
