#!/bin/sh
cd /Users/ueli/Documents/semio
for a in jogger sleeping-person lombardy-poplar; do for w in 1 2; do
  s=$(date +%s); /usr/bin/time -l repo tools exec bun -- "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset $a --quiet --workers $w --no-progress > /dev/null 2> ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf/mem-$a-w$w.err"
  echo "$a workers=$w wall $(($(date +%s)-s)) s rss $(awk '/maximum resident/ {printf "%d", $1/1048576}' ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf/mem-$a-w$w.err") MB" >> ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf/memory-probe.txt"
done; done
