#!/bin/zsh
# 🛰️ Detached cad react dev serve (port 6020) for runtime verification.
export PATH="/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$HOME/.local/bin:$PATH"
# Run under `screen -dmS semio-cad-react` so the serve outlives the agent shell.
LOG="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/🗑️generated/serve-cad-react.txt"
exec > "$LOG" 2>&1
cd "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript"
export NX_DAEMON=false SEMIO_RENDERER=react SEMIO_VITE_HMR=0 CAD_JS_RENDERER_PLAY_PORT=6020 S_OS_PORT=6020
date
bun ./📜️script.ts serve cad react prototype
echo "EXIT=$?"
date
