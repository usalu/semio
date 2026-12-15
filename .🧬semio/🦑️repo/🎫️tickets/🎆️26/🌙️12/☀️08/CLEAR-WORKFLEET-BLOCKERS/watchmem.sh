#!/bin/zsh
cd /Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS
until tail -n +1202 coordination.md | /usr/bin/grep -aE "^- MEM (1[0-9]|2[0-9]):[0-9]{2}: GREEN FOR FLIGHT 87" | /usr/bin/grep -avE "^- MEM 10:([0-3][0-9])" >/dev/null; do sleep 30; done
touch 🗑️generated/fly83/mem-green2
