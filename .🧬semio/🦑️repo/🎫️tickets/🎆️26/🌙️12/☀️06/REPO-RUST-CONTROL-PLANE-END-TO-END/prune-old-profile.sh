#!/bin/bash
M=/private/tmp/claude-501/s/488466868768/scratchpad/profile-switch.marker
B=/Users/ueli/Documents/semio/.cache/b/r/m/u/l/d/b/debug
n=0
for d in "$B"/build/*/* "$B"/incremental/*; do
  [ -d "$d" ] || continue
  [ -z "$(find "$d" -newer "$M" -print -quit)" ] && { rm -rf "$d"; n=$((n+1)); }
done
echo "pruned $n"; df -h /Users/ueli/Documents/semio/.cache/b/r/m | tail -1
