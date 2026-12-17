#!/bin/bash
cd /home/deck/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END"
repo run semio-framework-canvas-font-assets:build --language=en > "$T/🗑️generated/afu14-font2.log" 2>&1
echo "exit $?" >> "$T/🗑️generated/afu14-font2.log"
repo run @semio-tech/framework-os-dev:activate-puzzle3d-react-prototype --parallel=2 --language=en > "$T/🗑️generated/afu14-act3d.log" 2>&1
echo "exit $?" >> "$T/🗑️generated/afu14-act3d.log"
