#!/bin/sh
# Serves the Layout playground from the standalone copy made by make-app.sh, apart from the live tree; the fleet may compile for it.
APP=${APP:-/private/tmp/claude-501/s/133567992844/scratchpad/app}
cd "$APP" || { echo "no copy at $APP; run make-app.sh"; exit 2; }
for name in $(env | sed -n 's/^\(SEMIO_[A-Z0-9_]*\)=.*/\1/p;s/^\(NX_[A-Z0-9_]*\)=.*/\1/p;s/^\(CARGO_[A-Z0-9_]*\)=.*/\1/p'); do unset "$name"; done
export SEMIO_WORKSPACE_ROOT="$APP" SEMIO_VITE_HMR=0 SEMIO_LANGUAGE=en SEMIO_OWNER_POOL=off
exec repo ./📜️script.ts dev playground layout react prototype
