#!/bin/zsh
# 🛰️ Detached draw react prototype serve on port 6064 for runtime verification.
R=/Users/ueli/Documents/semio
export PATH="${REPO_PATH_PREFIX:+$REPO_PATH_PREFIX:}$R/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$HOME/.local/bin:$PATH"
LOG="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated/serve-draw-react.txt"
exec > "$LOG" 2>&1
cd "$R/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript"
export NX_DAEMON=false SEMIO_RENDERER=react SEMIO_VITE_HMR=0 DRAW_JS_RENDERER_PLAY_PORT=6064 S_OS_PORT=6064
date
bun ./📜️script.ts serve draw react prototype --catalog "$R/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"
echo "EXIT=$?"
date
