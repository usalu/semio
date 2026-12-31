#!/bin/sh
# usage: m22-fresh.sh ; is the hub's copy of g1-m22's unsent work fresh? After the running copy a new full listing (reads names, sizes, times only), then the comparison with the listing of 08:58 and with the copy: files changed or new since, that no journal and not the copy has with this size and time.
C="$(cd "$(dirname "$0")" && pwd)" || exit 9
while pgrep -f 'slow-copy.py m22' >/dev/null; do sleep 5; done
n=0; until python3 -u -B -I "$C/full-listing.py" m22 1; do n=$((n+1)); [ $n -ge 6 ] && { echo "LISTING FAILED"; exit 1; }; sleep 60; done
nice -n 14 python3 -B -I "$C/m22-fresh.py"
