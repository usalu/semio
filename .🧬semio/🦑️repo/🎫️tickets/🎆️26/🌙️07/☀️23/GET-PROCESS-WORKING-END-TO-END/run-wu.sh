#!/bin/zsh
# 🔬️ Single gated world-utility probe run (V=wu1, port 9579): P6 and U-Cut with the utility timeline preload.
cd "$(dirname $0)"; V=${V:-wu1}
LIGHT=1 PRELOAD_FILE=wu-preload.js TAG=$V-wu SCENARIO=process-actions-wu.json BIDI_PORT=${BIDI_PORT:-9579} ./run-forest-render.sh
