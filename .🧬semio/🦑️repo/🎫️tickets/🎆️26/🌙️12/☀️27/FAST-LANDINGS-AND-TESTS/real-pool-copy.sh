#!/bin/sh
# 🐜️ real-pool-copy.sh [--checkout <folder>] [--seed <n>]: lays ONE cold pool copy of the checkout with the code of the stage no-large-folder-is-cloned-at-once-stage and reports. real-pool-copy.sh --remove <work folder> clears it carefully. See real-pool-copy.py.
exec python3 -I "$(dirname "$0")/real-pool-copy.py" "$@"
