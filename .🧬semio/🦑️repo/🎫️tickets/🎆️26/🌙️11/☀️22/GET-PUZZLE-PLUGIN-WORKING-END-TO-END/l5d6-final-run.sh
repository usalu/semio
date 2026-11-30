#!/usr/bin/env bash
set -u
cd /home/deck/semio
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
tag=${1:-f1}; shift
p=semio-s-artifact-puzzle-5d-host-admission-tests; crate=$(echo "$p" | tr - _)
export SEMIO_NATIVE_LANE=5d SEMIO_NATIVE_CARGO_JOBS=2 SEMIO_NATIVE_REFRESH_LOCK=1
"$T/l5d6-tree-sampler.sh" "$crate" "$G/l5d6-$tag.peak" & s1=$!
"$T/l5d6-rustc-hwm.sh" "$crate" "$G/l5d6-$tag.hwm" & s2=$!
repo capacity run --memory=3500 -- timeout 14400 bash "$T/current-native-tests.sh" 🖐️5d -Z profile-rustflags --config "profile.test.package.\"$p\".rustflags=[\"-Zno-parallel-backend\"]" -p "$p" --lib --no-fail-fast "$@" > "$G/l5d6-$tag.log" 2>&1
rc=$?; kill $s1 $s2 2>/dev/null; echo "RC:$rc" >> "$G/l5d6-$tag.log"
