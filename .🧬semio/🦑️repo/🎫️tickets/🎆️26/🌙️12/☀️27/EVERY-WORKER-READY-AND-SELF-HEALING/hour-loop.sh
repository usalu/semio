#!/bin/zsh
# Every hour until 22:00: a small copy of what is new on m22, m08, m02 (one call at a time), see hour-save.py. Between 11 and 12 also once the other silent machines. A file HOUR-STOP in this folder ends it.
T="${0:A:h}"; cd "$T"; typeset -A F; F=(m22 forms); n=0
while [ "$(date +%H)" -lt 22 ] && [ ! -e HOUR-STOP ]; do n=$((n+1)); t=$(date +%s)
  L=(m22 m08 m02); [ $n = 1 ] && L=(m08 m02 m06 m01 m12 m03 m17 m11 m15 m20)
  for m in $L; do timeout 1500 python3 -I hour-save.py $m 01:00 $F[$m] || echo "$(date +%T) $m EXIT $?"; done
  echo "$(date +%T) round $n through"; while [ $(( $(date +%s) - t )) -lt 3600 ] && [ ! -e HOUR-STOP ]; do sleep 20; done
done
