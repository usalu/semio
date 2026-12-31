#!/bin/sh
# 🧹️ Clears what the clone trials made (`~/.l/oc-anew`, `~/.l/oc-disk`, the code copy), one entry at a time at the lowest priority, with free space before and after each. `rm -rf` never follows a link; run it under no-write-to-live.sh.
for path in "$HOME"/.l/oc-anew/trash-* "$HOME"/.l/oc-anew/pool-0 "$HOME"/.l/oc-anew "$HOME"/.l/oc-disk "$1"; do
 [ -e "$path" ] || continue
 before=$(df -k "$HOME" | awk 'END{print $4}'); began=$(date +%s); nice -n 19 rm -rf "$path"
 echo "$(date '+%H:%M:%S') removed $path in $(($(date +%s)-began)) s; free KiB $before -> $(df -k "$HOME" | awk 'END{print $4}')"
done
echo done
