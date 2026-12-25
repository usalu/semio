#!/bin/bash
# Plan B of the release build: the playground's own stages (session, components, transpile, engines) in the release profile, without the whole-tree graph planning. The site bundle follows separately.
set -u
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_STATIC_SITE=1 S_DATA_DIR=/semio SEMIO_LANGUAGE=en
cd /private/tmp/p6/app || exit 2
exec repo ./📜️script.ts dev playground raster react release
