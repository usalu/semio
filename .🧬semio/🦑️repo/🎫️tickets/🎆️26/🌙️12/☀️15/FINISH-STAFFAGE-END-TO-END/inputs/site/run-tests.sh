#!/bin/bash
# usage: run-tests.sh <listfile> <log> [level]
cd /Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage || exit 1
mapfile -t F < "$1" 2>/dev/null || { F=(); while IFS= read -r l; do F+=("$l"); done < "$1"; }
repo test-file --level="${3:-quick}" "${F[@]}" > "$2" 2>&1
echo "done $?" >> "$2"
