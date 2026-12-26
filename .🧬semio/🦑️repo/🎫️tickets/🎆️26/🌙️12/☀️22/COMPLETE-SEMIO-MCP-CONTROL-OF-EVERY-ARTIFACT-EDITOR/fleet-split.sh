#!/bin/bash
# ✂️ Builds a plugin component in two requests on one worker: bash fleet-split.sh <plugin> "<workers>" [MB below] [MB link] [compilers]. First everything below the component, then only the component with its link, from the freeze candidate. Both use the configuration release, because its settings are the same for a library and a component; prototype would compile the libraries for thin LTO. fleet-peak.py records the memory of both.
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated/fleet"; P="$1"; W="$2"; BELOW="${3:-3000}"; LINK="${4:-4300}"; J="${5:-2}"; D="$(cat "$G/view.digest")"; day=.cache/f/remote-operations/day; export FLEET_PAUSE=4 FLEET_DROPS=3
ask() {
  local n="$1" w="$2" mb="$3" pack="$4"; rm -f "$G/$n.log" "$G/$n.log.memory.tsv"
  (sleep 6; python3 "$T/fleet-peak.py" "$G/$n.log" "$pack" > "$G/$n.peak.txt" 2>&1) &
  FLEET_WORKERS="$w" python3 "$T/fleet-try.py" "$G/$n.log" 300 --memory="$mb" cargo carried --source="$D" --action=build --configuration=release --parallelism="$J" --target=wasm32-wasip2 --packages="$pack" --lib --output="$day/$n" 🌎️hub > /dev/null
  wait; echo "== $n: $(grep -aE '^cargo carried finished' "$G/$n.log" | tail -1)"; cat "$G/$n.peak.txt"; python3 "$T/fleet-checked.py" "$day/$n/cargo.log" "$pack" 2>/dev/null
}
ask "split-$P-below" "$W" "$BELOW" "semio-hub-$P"
grep -aq '"reason":"build-finished","success":true' "$day/split-$P-below/cargo.log" 2>/dev/null || { echo "below $P not built $(date +%T)"; exit 1; }
H="$(grep -aoE '^cargo carried finished on g1-m[0-9]+' "$G/split-$P-below.log" | tail -1 | grep -oE 'g1-m[0-9]+')"; echo "link of $P on $H $(date +%T)"
ask "split-$P-link" "$H" "$LINK" "semio-hub-$P-component"
find "$day/split-$P-link" -name '*.wasm' -exec stat -f '%z bytes %N' {} \;; date +%T
