#!/bin/bash
# 🎢️ Plan B for session, components, transpile and engines: the playground's own release stages in the frozen copy, without planning the whole graph. The bundle follows with `build.sh`.
APP=${APP:-/private/tmp/claude-501/flowapp}; cd "$APP" || exit 2
for name in $(env | sed -n 's/^\(SEMIO_[A-Z0-9_]*\)=.*/\1/p;s/^\(NX_[A-Z0-9_]*\)=.*/\1/p;s/^\(CARGO_[A-Z0-9_]*\)=.*/\1/p'); do unset "$name"; done
export SEMIO_WORKSPACE_ROOT="$APP" SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_STATIC_SITE=1 S_DATA_DIR=/semio SEMIO_LANGUAGE=en
exec repo ./📜️script.ts dev playground flow react release
