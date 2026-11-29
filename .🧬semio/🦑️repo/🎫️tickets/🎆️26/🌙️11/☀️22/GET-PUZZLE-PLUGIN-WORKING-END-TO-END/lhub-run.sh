#!/usr/bin/env bash
set -u
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
cd /home/deck/semio
tag=${1:-r1}
export SEMIO_NATIVE_LANE=hub SEMIO_NATIVE_CARGO_JOBS=1 SEMIO_NATIVE_REFRESH_LOCK=1
repo capacity run --memory=4500 -- timeout 7200 bash "$T/lreg-native.sh" 🌎️hub -p semio-hub-puzzle --test laws_2d --test laws_3d --test laws_5d --test surface --no-fail-fast > "$G/lhub-$tag.log" 2>&1
echo "RC:$?" >> "$G/lhub-$tag.log"
