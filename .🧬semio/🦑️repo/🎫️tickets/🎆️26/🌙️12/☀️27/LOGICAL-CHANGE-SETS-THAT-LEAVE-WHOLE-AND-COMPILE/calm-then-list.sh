#!/bin/sh
# usage: calm-then-list.sh; waits until the hub's load has been under 30 for five minutes, then lists m02, m06, m11 and m17 in full, gently (night-listings.py --day).
C="$(cd "$(dirname "$0")" && pwd)" || exit 9; q=0
while [ $q -lt 10 ]; do [ "$(sysctl -n vm.loadavg | awk '{print int($2)}')" -lt 30 ] && q=$((q+1)) || q=0; sleep 30; done
exec python3 -B -I "$C/night-listings.py" m02 m06 m11 m17 --day
