#!/bin/zsh
# 🔭 Records every entry change of the pristine Nx SDK graph directory with the processes alive at that moment.
D=/Users/ueli/Documents/semio/.cache/b/t/m/sdk/e921066ebbb960dda44a0bc1564a6691b8757dae055b440ccce291e9c918f62e/node_modules/nx/dist/src/core/graph
L="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated/pristine-nx-graph-watch.txt"
base=$(ls -a "$D" | tr '\n' ' '); m=$(stat -f %m "$D")
while true; do
 cur=$(ls -a "$D" | tr '\n' ' '); n=$(stat -f %m "$D")
 if [ "$cur" != "$base" ] || [ "$n" != "$m" ]; then { echo "== $(date +%T) mtime=$n entries: $cur"; ps -axo pid,ppid,etime,command | grep -v grep | grep -E "bun|nx|node" | cut -c1-260 | sed 's/M-[^ ]*//g' | head -40; } >> "$L"; base=$cur; m=$n; fi
 sleep 0.1
done
