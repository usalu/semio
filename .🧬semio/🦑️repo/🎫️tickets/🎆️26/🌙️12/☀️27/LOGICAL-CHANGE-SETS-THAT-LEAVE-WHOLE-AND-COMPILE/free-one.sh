#!/bin/sh
# usage: free-one.sh <m21> [minutes back] ; one machine: refresh its saved copy, sort what it works on again, look at the new files there once more, stage what may go (release-new.py). Lands nothing.
C="$(cd "$(dirname "$0")" && pwd)" || exit 9; m=$1; date +%T
nice python3 -B -I "$C/slow-copy.py" "$m" "${2:-420}" 2 | tail -1 | cut -c1-300; date +%T
python3 -B -I "$C/publish-reasons.py" "$m" 30 | cut -c1-300; python3 -B -u -I "$C/still-same.py" "$m" "R1 new" | tail -1 && python3 -B -I "$C/release-new.py" "$m" | cut -c1-230; date +%T
