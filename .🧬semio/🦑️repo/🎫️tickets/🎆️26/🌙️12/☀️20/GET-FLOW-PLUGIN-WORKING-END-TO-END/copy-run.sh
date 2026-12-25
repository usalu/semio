#!/bin/sh
# 🧊️ Runs one repo command inside the frozen copy, rooted there: copy-run.sh <repo arguments>...
APP=${APP:-/private/tmp/claude-501/flowapp}; cd "$APP" || exit 2
for name in $(env | sed -n 's/^\(SEMIO_[A-Z0-9_]*\)=.*/\1/p;s/^\(NX_[A-Z0-9_]*\)=.*/\1/p;s/^\(CARGO_[A-Z0-9_]*\)=.*/\1/p'); do unset "$name"; done
export SEMIO_WORKSPACE_ROOT="$APP" SEMIO_VITE_HMR=0 SEMIO_LANGUAGE=en SEMIO_OWNER_POOL=off SEMIO_BUILD_SERVICE=off
exec repo "$@"
