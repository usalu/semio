#!/bin/bash
# ⏳️ wait.sh <seconds> <pattern>: waits until a proof sheet matching the pattern is newer than 🗑️generated/f04/.seen, then lists the new ones and moves the mark.
T="$(cd "$(dirname "$0")/../.." && pwd)"; G="$T/🗑️generated"; [ -e "$G/f04/.seen" ] || touch -t 202612300519 "$G/f04/.seen"
for i in $(seq 1 $(($1 / 5))); do new=$(find "$G/proof" -maxdepth 1 -name "*.png" -newer "$G/f04/.seen" | grep -E "$2"); [ -n "$new" ] && break; sleep 5; done
date +%H:%M:%S; if [ -n "$new" ]; then sleep 4; touch "$G/f04/.seen"; echo "$new" | sed 's|.*/||'; fi
