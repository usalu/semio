#!/bin/sh
D=/Users/ueli/Library/Caches/semio/host-capacity
O="$1"; L="$2"; n=0
while ! grep -aq "^EXIT" "$L"; do
 echo "=== $(date +%s) grants"; for f in $D/grants/*.json; do [ -f "$f" ] && grep -a '"graph-plan"' "$f" | cut -c1-420; done
 echo "--- queue"; for f in $D/queue/*.json; do [ -f "$f" ] && cut -c1-420 "$f"; echo; done 2>/dev/null
 if [ $((n % 10)) -eq 0 ]; then echo "--- status"; SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Documents/semio/.cache repo capacity status 2>&1 | grep -a "running\|waiting" | grep -av diagnostic | cut -c1-260; fi
 n=$((n+1)); sleep 3
done
