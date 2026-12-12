#!/bin/sh
# 🧊 Runs one generation3d native stage through the envelope-issuing launcher; usage: g3d-stage.sh <stage> <script-relative-to-repo> [args...]; logs in generated.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END"
G="$T/🗑️generated"; mkdir -p "$G"
stage="$1"; shift
export SEMIO_OFFLOAD=never SEMIO_LANGUAGE=en
G3D_NATIVE_BUILD_MODE=prototype exec repo tools exec --light bun -- "$T/g3d-native-dev.ts" "$G" "$stage" "$@"
