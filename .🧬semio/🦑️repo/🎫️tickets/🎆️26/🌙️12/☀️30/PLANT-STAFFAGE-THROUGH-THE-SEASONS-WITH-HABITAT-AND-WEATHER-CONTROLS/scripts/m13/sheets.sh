#!/bin/bash
# 🖼️ m13: queues every sheet the brief asks for at the render server (one job a sheet, answered in order) and waits for all; one line per finished sheet in 🗑️generated/m13/sheets.log.
# Usage: sheets.sh <asset>…
T="$(cd "$(dirname "$0")/../.." && pwd)"; R="$T/scripts/m13/run.sh"; L="$T/🗑️generated/m13/sheets.log"
q() { "$R" sheet "$@" >> "$L" 2>&1 & sleep 0.2; }
for a in "$@"; do for v in front plan axonometric; do q "$a" --scale 50 --viewpoint "$v" --stages all --bare --width 2400; done; done
for a in "$@"; do q "$a" --scale 50 --viewpoint elevation --stages all --snow 1 --bare --width 2400; q "$a" --scale 50 --viewpoint elevation --stages all --style aquarell --bare --width 2400; done
for a in "$@"; do for s in 100 200 500; do for v in elevation plan; do q "$a" --scale "$s" --viewpoint "$v" --stages all --bare --width 2000; done; done; done
wait; echo "all done" >> "$L"
