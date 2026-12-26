#!/bin/zsh
cd /Users/ueli/Documents/semio
target=${1:-✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap}
log=/private/tmp/claude-501/s/512961534888/scratchpad/check.log
workers=(any)
for attempt in {1..60}; do
  worker=${workers[$(( (attempt - 1) % ${#workers} + 1 ))]}
  repo fleet run --on "$worker" --memory=2560 --seconds=3600 cargo check "$target" --language=en > "$log" 2>&1 &
  pid=$!
  stalled=0
  while kill -0 $pid 2>/dev/null; do
    sleep 30
    if tail -n 1 "$log" | grep -qE "catching up with the cut|waiting for a worker"; then (( stalled += 30 )); else stalled=0; fi
    if (( stalled >= 240 )); then kill $pid; break; fi
  done
  wait $pid
  code=$?
  if (( code == 0 )) || grep -qE "^error(\[E[0-9]+\])?:|could not compile" "$log"; then echo "EXIT $code after $attempt on $worker"; exit $code; fi
  echo "attempt $attempt on $worker refused or failed ($code): $(grep -vE '^ +at |^$|^Run ' $log | tail -2 | cut -c1-200)"
  sleep 45
done
echo "EXIT gave up"; exit 1
