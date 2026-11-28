#!/bin/zsh
# usage: run-list.sh <slot-dir> <list-file> <prefix>: offloads every listed proof test file (parallelism 2, retry until a worker ran it), then removes the slot
D="$(cd "$(dirname "$0")" && pwd)"
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
G=$T/wave-1127/🗑️generated/H175
k=0
for f in $(cat "$2"); do
  n=$(echo "$f" | sed -e "s#.*/proof/p/\\(t[0-9]*\\)/.*#\\1#" -e "s#.*/proof/q/\\(t0\\)/.*#q#" -e "s#.*/proof/\\(d[0-9]*\\)/.*#\\1#" -e "s#.*/\\(🩺️doctor\\)/.*#base-doctor#" -e "s#.*/\\(🧹️collector\\)/.*#base-collector#")
  zsh "$D/../H173/retry-offload.sh" "$f" "$G/$3-$n.json" 40 &
  k=$((k+1)); [ $((k%2)) -eq 0 ] && wait
done
wait
rm -r "$1"
echo finished > "$G/$3.finished"
