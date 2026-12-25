#!/bin/sh
# 🩺️ Prints the failure of the last site bundle without its noise: bundle-errors.sh
here=$(cd "$(dirname "$0")" && pwd -P); log="$here/🗑️generated/site/bundle.log"
n=$(grep -an 'error during build\|Build failed\|^error:' "$log" | head -1 | cut -d: -f1); [ -n "$n" ] && sed -n "$n,$((n+16))p" "$log" | cut -c1-500; grep -a 'transformed\|built in\|chunks' "$log" | tail -3
