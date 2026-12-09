#!/bin/zsh
[ -f $HOME/.l-H403/train-pause ] && exit 1
# exit 0 when a new land may start: running < cap; cap 2, 1 when system memory free < 25 % (memory_pressure) or swap more than 80 % used (the compressor hides pressure from memory_pressure)
L="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🗑️generated/H403"
r=$(( $(grep -c START $L/train.log) - $(grep -c END $L/train.log) ))
f=$(memory_pressure 2>/dev/null | awk -F': ' '/free percentage/{gsub("%","",$2); print int($2)}')
cap=2
(( ${f:-0} < 25 )) && cap=1
sw=$(sysctl -n vm.swapusage | awk '{gsub("M",""); printf "%d", ($6/$3)*100}')
(( ${sw:-0} > 80 && ${f:-0} < 50 )) && cap=1
(( r < cap ))
