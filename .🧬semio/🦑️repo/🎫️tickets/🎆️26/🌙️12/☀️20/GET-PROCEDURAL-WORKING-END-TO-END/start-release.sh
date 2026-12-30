#!/bin/bash
# ▶️ Starts the release component build with its three guards (disk, priority) detached. Usage: start-release.sh
cd "$(dirname "$0")" || exit 1; pgrep -f 'second-build/release\.sh' > /dev/null && { echo "already running"; exit 1; }
OFFLOAD=auto nohup bash second-build/release.sh > 🗑️generated/release.out 2>&1 &
sleep 3; nohup bash disk-pause.sh 12 > 🗑️generated/disk-pause.out 2>&1 & nohup bash prioritize-ours.sh > 🗑️generated/prioritize.out 2>&1 &
