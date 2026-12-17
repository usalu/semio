#!/bin/sh
# 🔁️ Pulse binding through the mesh gate (no fleet scheduler): for each origin, 24 s baseline, then repeated gate `collect` calls (disk census and collection on that machine) as the load, then `pulse-bind.mjs analyze`. One origin at a time; outlets are only read.
here=$(cd "$(dirname "$0")" && pwd)
mesh="$HOME/Library/Application Support/semio/fleet/mesh"
runtime=$(cat "$mesh/runtime")
export PULSE_BOUND="shellyplugmg3-083af2d66674.0,shellyplugmg3-083af2d66420.0,shellyplugmg3-b81f3f53aa58.0,shellypstripg4-d885acf15258.0,shellypstripg4-d885acec7c04.1"
mkdir -p "$here/🗑️generated"
for origin in "$@"; do
  rm -f "$here/🗑️generated/$origin.go" "$here/🗑️generated/$origin.end"
  "$runtime" "$here/pulse-bind.mjs" sample "$origin" 400 &
  sampler=$!
  sleep 24
  date +%s000 > "$here/🗑️generated/$origin.go"
  end=$(( $(date +%s) + 120 ))
  loads=""
  for worker in 1 2 3; do
    ( while [ "$(date +%s)" -lt "$end" ]; do "$runtime" "$mesh/mesh.mjs" call "$origin" collect >/dev/null 2>&1; done ) &
    loads="$loads $!"
  done
  wait $loads
  date +%s000 > "$here/🗑️generated/$origin.end"
  wait "$sampler"
  echo "== $origin"
  "$runtime" "$here/pulse-bind.mjs" analyze "$origin"
done
