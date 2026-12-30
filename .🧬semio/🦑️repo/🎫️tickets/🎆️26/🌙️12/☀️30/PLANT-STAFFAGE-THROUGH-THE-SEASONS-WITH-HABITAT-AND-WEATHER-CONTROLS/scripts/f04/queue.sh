#!/bin/bash
# 📮️ queue.sh <asset> [letters] [check|no-check]: asks for the proof of a plant once no other proof of the same plant is waiting or running, detached from the caller; output in 🗑️generated/f04/<asset>-run.txt
T="$(cd "$(dirname "$0")/../.." && pwd)"; a="$1"
nohup bash -c 'while pgrep -f "(proof|pass)\.sh [A-C]+ (no-)?check '"$a"'|proof\.ts '"$a"' " >/dev/null; do sleep 3; done; "'"$T"'/proof.sh" "'"${2:-ABC}"'" "'"${3:-check}"'" "'"$a"'" > "'"$T"'/🗑️generated/f04/'"$a"'-run.txt" 2>&1' >/dev/null 2>&1 &
disown
