#!/bin/zsh
cd /Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS
ok() { tail -n +$2 coordination.md | /usr/bin/grep -aE "^- $1 [0-9]{2}:[0-9]{2}: GREEN|^(- )?$1 [0-9:]+.*GREEN FOR (FLY83|FLIGHT 87)" >/dev/null; }
until ok WRV 1160 && ok MEM 1156 && ok RCU 1156; do sleep 30; done
touch 🗑️generated/fly83/go87
