#!/bin/zsh
# 🚢️ Builds and smokes the glTF site candidate from finished components; never writes the Pages checkout.
set -e -o pipefail
T=${0:A:h}
G=$T/🗑️generated
cd ${T%%/.🧬semio/*}
export SEMIO_LANGUAGE=en
step() { echo "STEP $1 $(date +%H:%M:%S)"; shift; "$@" }
step tools env SEMIO_BUILD_MODE=release repo ./📜️script.ts dev browser-tools editor graph > >(tee $G/site-tools.log | grep --line-buffered '^STEP') 2>&1
step assets repo ./📜️script.ts dev browser-assets release > >(tee $G/site-assets.log | grep --line-buffered '^STEP') 2>&1
step build repo ./📜️script.ts dev browser-build stdio-gltf release > >(tee $G/site-build.log | grep --line-buffered '^STEP') 2>&1
rm -rf .cache/scratch/gltf-release
step pack repo ./📜️script.ts dev browser-pack stdio-gltf .cache/b/p/m/vite/release/ba44ee79706d1095/out .cache/scratch/gltf-release/candidate > >(tee $G/site-pack.log | grep --line-buffered '^STEP') 2>&1
step smoke repo tools exec --light bun -- $T/pages-smoke.ts $PWD/.cache/scratch/gltf-release/candidate > >(tee $G/site-smoke.log | grep --line-buffered '^STEP') 2>&1
echo CANDIDATE-OK
