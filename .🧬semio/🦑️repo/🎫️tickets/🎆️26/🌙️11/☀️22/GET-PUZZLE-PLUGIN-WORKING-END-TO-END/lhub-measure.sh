#!/usr/bin/env bash
set -u
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
cd /home/deck/semio
tag=${1:-m1}
mkdir -p "$G/lhub-mono-$tag"
export SEMIO_NATIVE_LANE=hub SEMIO_NATIVE_CARGO_JOBS=1 SEMIO_NATIVE_REFRESH_LOCK=1
repo capacity run --memory=4500 -- timeout 7200 bash "$T/lreg-native.sh" 🌎️hub -Z profile-rustflags --config "profile.test.package.\"semio-hub-puzzle\".rustflags=[\"-Zno-parallel-backend\",\"-Ztime-passes\",\"-Zdump-mono-stats=$G/lhub-mono-$tag\"]" -p semio-hub-puzzle --lib --no-run > "$G/lhub-$tag.log" 2>&1
echo "RC:$?" >> "$G/lhub-$tag.log"
