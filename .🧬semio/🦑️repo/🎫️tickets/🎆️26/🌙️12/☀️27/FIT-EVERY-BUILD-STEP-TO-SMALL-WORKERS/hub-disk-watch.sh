#!/bin/sh
# 💽️ Waits until the hub has less than <GiB> free or the time <HHMM> has come, then says which. Reads only.
while [ "$(date +%H%M)" -lt "$2" ]; do f=$(df -g /System/Volumes/Data | tail -1 | awk '{print $4}'); [ "$f" -lt "$1" ] && { echo "BELOW $1 GiB: $f GiB free at $(date +%H:%M:%S)"; exit 1; }; sleep 60; done; echo "stayed above $1 GiB until $2, now $f GiB"
