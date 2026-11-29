#!/bin/zsh
# 🧊️ Waits for every other native build to finish, then builds and stages the Flow component (-j1) and serves the WGPU playground on 6119.
TF="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END"; G="$TF/🗑️generated"
cd /Users/ueli/Documents/semio || exit 1
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
while pgrep -f 'build-live-requester.mjs' >/dev/null || pgrep -f 'rustc --crate-name' >/dev/null; do sleep 20; done
echo "$(date +%T) build"; "$BUN" "$TF/build-live-requester.mjs" --flow > "$G/wgpu-lane-flow-native-build.log" 2>&1 || { echo "build failed"; exit 1; }
echo "$(date +%T) stage"; "$BUN" "$TF/stage-live-requester.ts" "$G/wgpu-lane-flow-native-build.log" "$G/native-flow-module" flow > "$G/wgpu-lane-flow-stage-native.log" 2>&1 || { echo "stage failed"; exit 1; }
for p in $(lsof -ti tcp:6119 -sTCP:LISTEN 2>/dev/null); do kill $p; done
echo "$(date +%T) serve"
SEMIO_WORKSPACE_ROOT=/Users/ueli/Documents/semio SEMIO_PLUGIN=generation3d SEMIO_RENDERER=wgpu SEMIO_BUILD_MODE=prototype VITE_SEMIO_PLUGIN=generation3d VITE_SEMIO_RENDERER=wgpu S_OS_PORT=6119 SEMIO_VITE_HMR=0 S_LOCAL_ONLY=1 \
 S_G3D_WASM="$G/wgpu-current-bindings" S_G3D_BROWSER="$G/wgpu-current-browser" SEMIO_PROBE_FLOW_MODULE_DIR="$G/native-flow-module" \
 exec "$BUN" "$TF/native-launch.ts" . "$BUN" "$TF/serve-generation3d-wgpu-native.ts" > "$G/wgpu-lane-serve-6119.log" 2>&1
