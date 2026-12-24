#!/bin/bash
# Every five minutes, for at most the given number of hours: asks g1-server to run its own collector of rebuildable caches while the fleet store has less than 31 GiB free. Usage: keep-store-room.sh [hours]. Coordinator only.
end=$(( $(date +%s) + ${1:-3} * 3600 ))
while [ "$(date +%s)" -lt "$end" ]; do
  free=$(df -g /Volumes/semio-store | awk 'END{print $4}')
  if [ "${free:-99}" -lt 31 ]; then SEMIO_LANGUAGE=en repo fleet mesh call g1-server collect 2>/dev/null | grep -E '"(freeBeforeBytes|freeAfterBytes)"' | tr -d '\n'; echo " $(date +%T) was $free GiB"; fi
  sleep 300
done
