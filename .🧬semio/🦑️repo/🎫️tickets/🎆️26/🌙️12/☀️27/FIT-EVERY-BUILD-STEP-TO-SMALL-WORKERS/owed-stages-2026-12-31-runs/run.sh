#!/bin/sh
# 🚂️ run.sh <label> <stage> <list file>: one light run of the listed tests of a stage from the root of the checkout, log in ../🗑️generated/owed-stages. Nothing starts below 28 GiB of free disk.
cd /Users/ueli/Documents/semio || exit 2
F=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; G="$F/🗑️generated/owed-stages"; label=$1; stage=$2; list=$3
free=$(df -g /Users/ueli | awk 'NR==2{print $4}'); [ "$free" -ge 28 ] || { echo "free disk $free GiB, below 28: not started" | tee "$G/$label.log"; exit 3; }
n=0; set --; while IFS= read -r f; do [ -n "$f" ] && set -- "$@" "$f"; done < "$list"
nice -n 19 sh "$F/parallel-stage-test.sh" "$stage" "$@" > "$G/$label.log" 2>&1; code=$?; echo "EXIT $code" >> "$G/$label.log"
dir=$(sed -n 's/.*files ran, worst exit [0-9]*, logs //p' "$G/$label.log" | tail -1); [ -d "$dir" ] && for l in "$dir"/*.line; do b=${l%.line}; head -1 "$l"; grep '^(fail)' "$b.log" | sed 's/^/    /'; done > "$G/$label.files.txt"
exit $code
