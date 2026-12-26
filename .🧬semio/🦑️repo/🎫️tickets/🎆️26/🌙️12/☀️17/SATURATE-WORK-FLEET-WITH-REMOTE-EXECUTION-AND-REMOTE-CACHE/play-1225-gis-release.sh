#!/bin/zsh
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE"
G="$T/🗑️generated/play-1225"
log="$G/gis-release.log"
for attempt in {1..80}; do
  repo fleet run --on any --seconds=14400 cargo build --configuration=release --target=wasm32-wasip2 --packages=semio-hub-gis-component --output="$G/wasm/gis" 🌎️hub --language=en > "$log" 2>&1
  code=$?
  if (( code == 0 )); then echo "EXIT 0 after $attempt"; exit 0; fi
  if grep -qE "^error(\[E[0-9]+\])?: |could not compile" "$log" && ! grep -q "admission-tempfail" "$log"; then echo "EXIT $code compile error after $attempt"; exit $code; fi
  echo "attempt $attempt ($code): $(grep -ohE 'accepted by g1-m[0-9]+' $log | tail -1) $(grep -vE '^ +at |^$|^Run |^\[[0-9]' $log | tail -2 | cut -c1-250)"
  sleep 60
done
echo "EXIT gave up"; exit 1
