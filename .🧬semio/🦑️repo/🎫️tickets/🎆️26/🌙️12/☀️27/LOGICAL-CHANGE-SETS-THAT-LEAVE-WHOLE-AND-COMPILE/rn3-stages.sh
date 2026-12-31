#!/bin/sh
# ⏱️ Runs guards on stages one after the other with /usr/bin/time -l: rn3-stages.sh <label> <script> <stage> [arguments]
cd "$(dirname "$0")" || exit 2
label=$1;script=$2;shift 2
/usr/bin/time -l nice -n 19 python3 -I "$script" "$@" > "🗑️generated/rn3-$label.log" 2>&1
echo "exit $?" >> "🗑️generated/rn3-$label.log"
grep -E "^\[rust\] [a-z0-9-]+-stage:|real|maximum resident|^exit|could not judge" "🗑️generated/rn3-$label.log" | cut -c1-500
