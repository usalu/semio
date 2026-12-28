#!/bin/sh
# 🏠 One heavy job for one house sheet: check, 2D look of every scale and the 3D look of the scales given (default all four), one bun process after the other, each with its peak memory printed (MB). Run under one grant: repo capacity run --memory=1500 --cpu=1 -- sh h-job.sh <slug> [scales]
cd "$(dirname "$0")" || exit 1
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
slug=$1
scales=${2:-"500 200 100 50"}
peak() { awk '/maximum resident set size/ { printf "   peak %d MB\n", $1 / 1048576 }' "$1"; rm -f "$1"; }
T=$(mktemp)
/usr/bin/time -l -o "$T" "$BUN" check.ts "$slug" 2>&1 | sed -E 's/ real \[[^]]*\]//g'; peak "$T"
for scale in $scales; do
  /usr/bin/time -l -o "$T" "$BUN" h-look.ts "$slug" --scales "$scale" --width 2400 2>&1 | sed -E "s|.*/||"; peak "$T"  # the 2D sheet of one scale per process: all four in one process peaked at 1414 MB
  px=1.25  # 25 px per metre: a house site of 40 m is 1000 px (the default 8 is 160 px per metre, meant for 2 m figures, and takes gigabytes on a house)
  /usr/bin/time -l -o "$T" "$BUN" look3d.ts --asset "$slug" --scale "$scale" --px-per-mm "$px" --terrain "$(cat "../🗑️generated/aquarell/terrain/$slug.txt" 2>/dev/null)" 2>&1 | grep -E "issue|ENVELOPE|silhouette|like with like|^  |rest:|rror|ok" | sed -E "s/^/  $scale /; s/\(real [^)]*\)//g"; peak "$T"
done
