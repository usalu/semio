#!/bin/zsh
# prints 0 when a new land may start: running < cap, cap 3 while load<35 and images<28, else 2
L="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🗑️generated/H403"
r=$(( $(grep -c START $L/train.log) - $(grep -c END $L/train.log) ))
l=$(sysctl -n vm.loadavg | awk '{print int($2)}')
i=$(hdiutil info | grep -c image-path)
cap=2
sw=$(sysctl -n vm.swapusage | awk '{gsub("M","",$9); print int($9)}')
(( sw < 1024 )) && cap=1
(( r < cap ))
