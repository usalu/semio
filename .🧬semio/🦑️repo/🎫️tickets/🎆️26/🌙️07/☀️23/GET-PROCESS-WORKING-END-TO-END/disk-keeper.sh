#!/bin/zsh
# 🧹 Runs `repo cache gc --reclaim` every 10 minutes while host free space is below ${FLOOR_GIB:-32} GiB, until ${UNTIL_EPOCH}.
export SEMIO_CACHE_PLACEMENT=checkout
G=${0:A:h}/🗑️generated
until (( $(date +%s) > ${UNTIL_EPOCH:-0} )); do
  free=$(df -g /System/Volumes/Data | awk 'NR==2{print $4}')
  if (( free < ${FLOOR_GIB:-32} )) && ! pgrep -f 'repo cache gc' >/dev/null; then
    echo "$(date +%T) free=${free}GiB gc" >> $G/disk-keeper.log
    timeout 1200 repo cache gc --reclaim=12GiB --language=en >> $G/disk-keeper.log 2>&1
    echo "$(date +%T) after=$(df -g /System/Volumes/Data | awk 'NR==2{print $4}')GiB" >> $G/disk-keeper.log
  fi
  sleep 600
done
