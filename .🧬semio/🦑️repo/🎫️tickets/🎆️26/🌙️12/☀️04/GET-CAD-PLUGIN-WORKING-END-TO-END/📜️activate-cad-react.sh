#!/bin/zsh
# 🔁 Activates the cad guest into the react prototype plugin-modules tree via the repo control plane.
export PATH="$HOME/.local/share/semio/launcher/bin:/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$HOME/.local/bin:$PATH"
LOG="${ACTIVATE_LOG:-/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/🗑️generated/activate-cad-react.txt}"; : > "$LOG"
cd /Users/ueli/Documents/semio
date >> "$LOG"
repo run --source=${ACTIVATE_SOURCE:-snapshot} @semio-tech/framework-os-dev:activate-cad-react-prototype --lang=en >> "$LOG" 2>&1; echo "EXIT=$?" >> "$LOG"; date >> "$LOG"
echo "ACTIVATE-DONE" >> "$LOG"
