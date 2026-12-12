#!/bin/sh
# 🧊 Serves the activated generation3d react prototype on 6018 through the envelope-issuing launcher (stage serve-g3d).
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END"
export S_OS_PORT=6018 S_LOCAL_ONLY=1 SEMIO_VITE_HMR=0
exec sh "$T/g3d-stage.sh" serve-g3d "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts" serve generation3d react prototype
