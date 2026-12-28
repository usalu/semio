#!/bin/zsh
# 🔁️ Runs serve-gltf.sh again while only the machine, not the code, stops it: the disk inventory limit or a warden stop.
ticket=${0:A:h}
log="$ticket/🗑️generated/dev.log"
for attempt in 1 2 3 4 5 6; do
  zsh "$ticket/serve-gltf.sh"
  cp "$log" "$ticket/🗑️generated/dev-last.log"
  grep -qE 'Bounded APFS inventory required|cancelled by the memory warden|the host memory warden cancelled|exit 144' "$log" || break
  sleep 60
done
