#!/bin/sh
# 👀️ Ends at the first error or the end of a build log, on low disk, or when the build has not started in time: watch-build.sh <log name> [minutes to wait for the start]
T="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; L="$T/🗑️generated/cargo/$1.log"; end=$(($(date +%s) + ${2:-90} * 60))
while :; do
  if [ -f "$L" ]; then
    grep -aqE "^(workspace: )?error(\[|:)|error: could not compile" "$L" && { echo ERROR; grep -aA7 -E "^(workspace: )?error(\[|:)" "$L" | cut -c1-300 | head -60; break; }
    grep -aq "Captured Cargo lock mismatch" "$L" && { echo LOCK MISMATCH; grep -am1 "Captured Cargo lock mismatch" "$L" | cut -c1-400; break; }
    grep -aqE "ended with exit code" "$L" && { echo ENDED; grep -av '"stage"' "$L" | tail -5 | cut -c1-300; break; }
  elif [ "$(date +%s)" -gt "$end" ]; then echo "NOT STARTED"; cat "$T/🗑️generated/cargo/lock/name"; break; fi
  [ "$(df -g /System/Volumes/Data | awk 'NR==2{print $4}')" -lt 8 ] && { echo "LOW DISK"; break; }
  sleep 20
done; date
