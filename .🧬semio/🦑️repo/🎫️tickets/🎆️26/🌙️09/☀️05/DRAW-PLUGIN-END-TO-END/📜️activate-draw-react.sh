#!/bin/zsh
# 🔁 Activates the draw guest into the react prototype plugin-modules tree via the repo control plane.
R=/Users/ueli/Documents/semio
export PATH="${REPO_PATH_PREFIX:+$REPO_PATH_PREFIX:}$R/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$HOME/.local/bin:$PATH"
REPO="${REPO_BIN:-repo}"
LOG="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated/activate-draw-react.txt"; : > "$LOG"
cd "$R"
date >> "$LOG"
SEMIO_LANGUAGE=en "$REPO" run --source=${ACTIVATE_SOURCE:-live} @semio-tech/framework-os-dev:activate-draw-react-prototype >> "$LOG" 2>&1; echo "EXIT=$?" >> "$LOG"; date >> "$LOG"
echo "ACTIVATE-DONE" >> "$LOG"
