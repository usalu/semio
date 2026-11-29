#!/bin/zsh
T=${0:A:h}; W=$T/🗑️generated/details/watch.log
while true; do echo "$(date +%T) mem=$(memory_pressure | tail -1 | grep -oE '[0-9]+')% disk=$(df -g /Users/ueli/Documents/semio | tail -1 | awk '{print $4}') rustc: $(ps -eo pid,etime,rss,command | grep '[r]ustc --crate-name semio_hub_stdio_office' | awk '{printf "%s %s %dMB",$1,$2,$3/1024}')" >> $W; sleep 10; done
