#!/bin/zsh
# 🏗️ Builds the current glTF descriptors, then verifies a new Pages candidate.
set -eu
T=${0:A:h}
G=$T/🗑️generated
cd -- "${T%%/.🧬semio/*}"
export SEMIO_LANGUAGE=en
export SEMIO_WORKSPACE_ROOT=$PWD
export SEMIO_HOST_CAPACITY_PRIORITY=interactive
repo tools exec --light bun -- "$T/verify-store-replay-closure.ts" --descriptors-only
printf '%s\n' "STEP describe"
repo ./📜️script.ts dev browser-describe stdio-mesh stdio > "$G/describe.log" 2>&1 || {
  printf '%s\n' "Descriptor build failed; see $G/describe.log" >&2
  exit 1
}
SEMIO_GLTF_DESCRIPTOR_LOG="$G/describe.log" "$T/build-candidate.sh" "$@"
