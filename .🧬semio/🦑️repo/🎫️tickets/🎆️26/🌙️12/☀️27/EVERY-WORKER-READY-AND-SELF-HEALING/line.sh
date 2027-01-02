#!/bin/sh
# 📏️ The ten-minute line with all alarms at one look: line.sh <output of three-figures> <folder of outputs> <task>…
T="$2"; head -1 "$T/$1.output"; shift 2; for t in "$@"; do grep -HE "RING|WORSE|ABOVE|BACK|START|ended \|" "$T/$t.output" 2>/dev/null | sed "s#.*/##" | tail -1 | cut -c1-240; done
tail -1 g1-m21-seldom-2027-01-01.log; tail -1 g1-m21-comes-back-2027-01-01.log; tail -1 g1-m03-minutes-2027-01-01.log; tail -1 first-real-clearing-g1-m10-2027-01-01.log | cut -c1-130; tail -1 lost-bell-2027-01-01.log | cut -c1-170; grep "ten min" event-source-2027-01-01.log | tail -1 | cut -c1-58; date +%T
