#!/bin/zsh
# 🔁 Restage the cad guest wasm into the served react dev plugin-modules tree.
export PATH="/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$HOME/.local/bin:$PATH"
LOG="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/🗑️generated/activate-cad-react.txt"
cd /Users/ueli/Documents/semio
export CARGO_PROFILE_WASM_DEV_DEBUG=false NX_DAEMON=false SEMIO_RENDERER=react CAD_JS_RENDERER_PLAY_PORT=6020
date >> "$LOG"
repo run @semio-tech/framework-os-dev:activate-cad-react-dev >> "$LOG" 2>&1; rc=$?
echo "EXIT=$rc" >> "$LOG"
date >> "$LOG"
ls -la "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript/dist/dev/🔌️plugin-modules/📐️cad/" >> "$LOG" 2>&1
echo "ACTIVATE-DONE" >> "$LOG"
