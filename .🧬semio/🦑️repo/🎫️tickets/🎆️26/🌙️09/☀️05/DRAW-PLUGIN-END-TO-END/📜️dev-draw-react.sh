#!/bin/zsh
# 🛰️ Draw react prototype dev serve on port 6064 through `repo run`, the only caller that grants the native capabilities the serve reads; DEV_EXCLUDE=1 after a completed activation.
R=/Users/ueli/Documents/semio
export PATH="$R/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$HOME/.local/bin:$PATH"
LOG="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated/dev-draw-react.txt"
exec > "$LOG" 2>&1
cd "$R"
export SEMIO_REPO_BINARY="$HOME/.local/bin/repo" SEMIO_LANGUAGE=en SEMIO_PLUGIN=draw SEMIO_RENDERER=react SEMIO_VITE_HMR=0 S_OS_PORT=6064 S_LOCAL_ONLY=1
date
"$SEMIO_REPO_BINARY" run --source=live @semio-tech/framework-os-dev:dev-draw-react-prototype ${DEV_EXCLUDE:+--exclude-dependencies}
echo "EXIT=$?"
date
