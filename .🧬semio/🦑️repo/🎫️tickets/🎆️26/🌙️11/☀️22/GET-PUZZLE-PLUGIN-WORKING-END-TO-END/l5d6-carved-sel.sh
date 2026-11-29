#!/usr/bin/env bash
set -u
cd /home/deck/semio
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
tag=${1:-c1}; shift
extra=${L5D6_EXTRA:-}
read -ra crates <<< "${L5D6_CRATES:-host-admission-tests fill-tests panels-tests board2d-tests world3d-tests gesture-kinds-tests}"
export SEMIO_NATIVE_LANE=5d SEMIO_NATIVE_CARGO_JOBS=1 SEMIO_NATIVE_REFRESH_LOCK=1
flags=(-Z profile-rustflags); pk=(); samplers=()
for c in "${crates[@]}"; do
  p="semio-s-artifact-puzzle-5d-$c"
  flags+=(--config "profile.test.package.\"$p\".rustflags=[\"-Zno-parallel-backend\",\"--cfg=l5d6_$tag\"${extra:+,$extra}]")
  pk+=(-p "$p")
  "$T/l5d6-tree-sampler.sh" "$(echo "$p" | tr - _)" "$G/l5d6-$tag-$c.peak" & samplers+=($!)
done
repo capacity run --memory=4800 -- timeout 7200 bash "$T/current-native-tests.sh" 🖐️5d "${flags[@]}" "${pk[@]}" --lib "$@" > "$G/l5d6-$tag.log" 2>&1
rc=$?; kill "${samplers[@]}" 2>/dev/null; echo "RC:$rc" >> "$G/l5d6-$tag.log"
