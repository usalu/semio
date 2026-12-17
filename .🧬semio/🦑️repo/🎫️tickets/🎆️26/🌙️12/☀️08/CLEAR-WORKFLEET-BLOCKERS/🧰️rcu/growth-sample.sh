#!/bin/bash
out="$1"; cd /Users/ueli/Documents/semio
{
echo "== $(date +%H:%M:%S)"
df -k /System/Volumes/Data | tail -1
sysctl vm.swapusage
echo "-- snapshots"; tmutil listlocalsnapshots / 2>&1 | head -5
echo "-- .cache/*"; for d in .cache/*; do printf "%s %s\n" "$(du -sk "$d" 2>/dev/null | cut -f1)" "$d"; done | sort -rn | head -12
echo "-- ~/.lv/o"; for d in ~/.lv/o/*; do printf "%s %s\n" "$(du -sk "$d" 2>/dev/null | cut -f1)" "$d"; done | sort -rn | head -5
echo "-- Library/Caches/semio"; for d in ~/Library/Caches/semio/*; do printf "%s %s\n" "$(du -sk "$d" 2>/dev/null | cut -f1)" "$d"; done | sort -rn | head -6
echo "-- var/folders"; du -sk /private/var/folders 2>/dev/null
echo "-- vm"; du -sk /private/var/vm 2>/dev/null
} > "$out" 2>&1
