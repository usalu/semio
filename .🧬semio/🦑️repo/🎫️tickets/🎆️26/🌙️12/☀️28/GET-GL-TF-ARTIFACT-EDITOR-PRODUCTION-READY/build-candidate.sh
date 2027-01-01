#!/bin/zsh
# 🚢️ Builds and verifies a Pages candidate from successfully published components.
set -eu
T=${0:A:h}
G=$T/🗑️generated
C=$G/c
V=${1:-}
cd -- "${T%%/.🧬semio/*}"
export SEMIO_LANGUAGE=en
D=${SEMIO_GLTF_DESCRIPTOR_LOG:-}
if [[ ! -f "$D" || ! -r "$D" ]]; then
  printf '%s\n' "Provide the readable browser-describe log in SEMIO_GLTF_DESCRIPTOR_LOG" >&2
  exit 1
fi
if [[ -e "$C" ]]; then
  printf '%s\n' "Candidate already exists at $C" >&2
  exit 1
fi
step() {
  local name=$1
  shift
  printf '%s\n' "STEP $name"
  "$@" > "$G/site-$name.log" 2>&1 || {
    printf '%s\n' "Failed at $name; see $G/site-$name.log" >&2
    return 1
  }
}
native_cores() {
  local name=$1
  shift
  step "$name" repo tools exec --light python -- "$T/verify-component-output.py" \
    .cache/b/p/m/browser/release/modules --descriptor-log "$D" --workspace "$PWD" "$@"
}
native_cores sources
step preflight repo tools exec --light bun -- "$T/verify-store-replay-closure.ts"
SEMIO_BUILD_MODE=release step tools repo ./📜️script.ts dev browser-tools editor graph
step assets repo ./📜️script.ts dev browser-assets release
step build repo ./📜️script.ts dev browser-build stdio-gltf release
if [[ -z "$V" ]]; then
  step output repo tools exec --light bun -- "$T/vite-output.ts" "$G/vite-output"
  IFS= read -r V < "$G/vite-output"
fi
SEMIO_RELEASE_KIND=release step pack repo ./📜️script.ts dev browser-pack stdio-gltf "$V" "$C"
native_cores native-cores --candidate "$C"
step smoke repo capacity run --operation=test-file -- repo tools exec --light bun -- "$T/pages-smoke.ts" "$C"
printf '%s\n' "Verified candidate at $C"
