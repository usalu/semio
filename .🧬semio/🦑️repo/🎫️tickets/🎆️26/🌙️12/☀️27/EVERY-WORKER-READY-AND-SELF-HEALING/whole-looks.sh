#!/bin/zsh
# After the first hourly round: one whole look per silent machine, first m22 and m08 (a reset order is in force), then the oldest, at most two machines at once, see hour-save.py --wide. HOUR-STOP ends it.
cd "${0:A:h}"; for i in $(seq 720); do grep -q "round 1 through" hour-loop.txt && break; sleep 10; done
one() { for m in "$@"; do [ -e HOUR-STOP ] && return; timeout 7200 python3 -I hour-save.py $m 01:00 --wide || echo "$(date +%T) $m EXIT $?"; done }
one m22 m20 m11 m17 m18 m06 m01 & one m08 m15 m02 m03 m12 & wait; echo "$(date +%T) whole looks through"
