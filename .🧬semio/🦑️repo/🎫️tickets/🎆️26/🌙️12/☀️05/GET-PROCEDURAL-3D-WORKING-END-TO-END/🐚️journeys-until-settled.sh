#!/usr/bin/env bash
# 🧭️ Reruns the generation3d `repo journeys` gate while it exits 75 (live-tree churn) or 76 (fresh process admission), raising each queued attempt to top priority; logs to $1.N.log, final code to $1.exit.
log="$1"; cases="${2:-mount}"; attempts="${3:-8}"
cd /Users/ueli/Documents/semio || exit 2
for i in $(seq 1 "$attempts"); do
  SEMIO_LANGUAGE=en repo journeys "✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🔣️.json" --cases "$cases" --offload never > "$log.$i.log" 2>&1 &
  pid=$!
  ( until grep -q "Queued in the scheduler" "$log.$i.log" 2>/dev/null || ! kill -0 $pid 2>/dev/null; do sleep 15; done; sleep 5
    k=$(repo scheduler status 2>&1 | grep -o "run @semio-tech/framework-os-dev:journeys#[0-9a-f]*" | tail -1)
    [ -n "$k" ] && repo scheduler prioritize "$k" --priority=top --lang=en >/dev/null 2>&1 ) &
  wait $pid; code=$?
  echo "attempt $i exit $code" >> "$log.attempts"
  [ "$code" -ne 75 ] && [ "$code" -ne 76 ] && break
  sleep 30
done
echo "$code" > "$log.exit"
