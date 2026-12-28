#!/bin/zsh
# 🔁️ Runs describe-cut.sh again while only a half-arrived package list stops it before the copy is taken; every other outcome ends the loop. Arguments: the plugins.
ticket=${0:A:h}
log="$ticket/🗑️generated/build/describe-cut.log"
for attempt in {1..70}; do
  while [[ -n "$(python3 -I ~/semio-gltf-work/inherit-gaps.py | grep -E 'not in (Cargo.toml|🌎️hub/Cargo.toml|✏️s/Cargo.toml|✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml) ')" ]] && (( waited++ < 60 )); do sleep 20; done
  names=$(zsh ~/semio-gltf-work/names/check.sh)
  if [[ $names == *(USE|QUAL|MISSING|OVER)* ]]; then print "$(date +%T) names still missing:\n$names"; (( blocked++ < 40 )) || break; sleep 45; continue; fi
  print "$(date +%T) names complete: $names"
  zsh "$ticket/describe-cut.sh" "$@"
  grep -q '^\[snapshot\] source root' "$log" && break
  grep -q 'CargoLockRefused' "$log" || break
  print "$(date +%T) attempt $attempt: package lists not complete yet"
  sleep 45
done
print "attempts $attempt"
