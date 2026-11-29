#!/usr/bin/env bash
set -u
cd /home/deck/semio
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
p=${1:-semio-s-artifact-puzzle-5d-host-admission-tests}
tag=${2:-m1}
mkdir -p "$G/l5d6-mono-$tag"
export SEMIO_NATIVE_LANE=5d SEMIO_NATIVE_CARGO_JOBS=1
crate=$(echo "$p" | tr - _); "$T/l5d6-tree-sampler.sh" "$crate" "$G/l5d6-$tag.peak" & sampler=$!
repo capacity run --memory=4800 -- timeout 7200 bash "$T/current-native-tests.sh" 🖐️5d -Z profile-rustflags --config "profile.test.package.\"$p\".rustflags=[\"-Zno-parallel-backend\",\"-Ztime-passes\",\"--cfg=l5d6_$tag\",\"-Zdump-mono-stats=$G/l5d6-mono-$tag\"]" -p "$p" --lib --no-run > "$G/l5d6-$tag.log" 2>&1
rc=$?; kill $sampler 2>/dev/null; echo "RC:$rc" >> "$G/l5d6-$tag.log"
