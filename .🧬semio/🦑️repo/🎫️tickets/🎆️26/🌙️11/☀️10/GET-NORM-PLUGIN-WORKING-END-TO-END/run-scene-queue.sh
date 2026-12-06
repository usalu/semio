#!/bin/sh
# usage: run-scene-queue.sh <std-dir>:<k> ... ; runs the subject facet of each scene case sequentially, capacity-wrapped
cd /Users/ueli/Documents/semio
for pair in "$@"; do
  d=${pair%%:*}; k=${pair##*:}
  O="✏️s/🔌️plugins/📕️norm/🗿️artifacts/$d/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene"
  sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/run-scene-case.sh" quick run "$O" "🎬️scene-$k-1" "sub-$k"
done
