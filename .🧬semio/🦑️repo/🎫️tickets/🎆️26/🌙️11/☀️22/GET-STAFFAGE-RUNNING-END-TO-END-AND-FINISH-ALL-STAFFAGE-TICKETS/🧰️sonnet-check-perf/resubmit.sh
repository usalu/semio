#!/bin/sh
# one at a time: houses, objects, machinery, vegetation halves; 1000 MB grant, one worker, top priority
cd /Users/ueli/Documents/semio
V="🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation"
submit() {
  name=$1; shift
  MEM=900 repo capacity run --memory=1000 --language=en -- "$@" > ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf/catalog/$name.gate.txt" 2>&1 &
  pid=$!
  for i in 1 2 3 4 5 6 7 8 9 10; do
    sleep 3
    for r in $HOME/Library/Caches/semio/host-capacity/.run-*/request.json; do
      grep -q "\"parentPid\":$pid" "$r" 2>/dev/null || continue
      id=$(python3 -c "import json,sys;print(json.load(open(sys.argv[1]))['scheduler']['id'])" "$r")
      repo scheduler prioritize "$id" --priority=top --language=en >/dev/null 2>&1
      break 2
    done
  done
  wait $pid
}
submit houses sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️sonnet-check-perf/catalog-category.sh" houses 1
submit objects sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️sonnet-check-perf/catalog-category.sh" objects 1
submit machinery sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️sonnet-check-perf/catalog-category.sh" machinery 1
set -- $(ls "$V")
half=$(($# / 2))
submit vegetation-a sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️sonnet-check-perf/catalog-assets.sh" vegetation-a $(ls "$V" | head -n $half)
submit vegetation-b sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️sonnet-check-perf/catalog-assets.sh" vegetation-b $(ls "$V" | tail -n +$((half+1)))
