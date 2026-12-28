#!/bin/bash
# Saves the set-aside texts of the machines named, one after the other. Usage: set-aside-all.sh <machine>…
D="$(cd "$(dirname "$0")" && pwd)"; O="$D/🗑️generated/set-aside-all.txt"
for m in "$@"; do nice -n 15 python3 -I "$D/set-aside-save.py" "$m" >> "$O" 2>&1; echo "SET ASIDE $m exit $? $(date +%T)" >> "$O"; done
