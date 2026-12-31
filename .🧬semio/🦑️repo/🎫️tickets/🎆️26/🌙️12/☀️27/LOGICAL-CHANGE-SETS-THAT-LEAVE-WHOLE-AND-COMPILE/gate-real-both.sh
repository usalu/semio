#!/bin/sh
# usage: gate-real-both.sh ; the good and then the broken set of gate-real-run.ts on g1-m21, one watched job after the other, start from 1,800 MB (word of the coordinating session, 31 December, 05:21, for this run). `broken` runs only when `good` ended with 0 and its own source is uploaded; it waits at most 60 s for that, so that the machine is not kept.
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"; W="$T/../RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/one-watched-job.py"; cd "${T%/.🧬semio/*}" || exit 9
run() { echo "$(date +%T) $1 starts"; python3 -I "$W" g1-m21 1800 20 12 30 "$G/gate-real-$1.watch.log" -- repo --language=en tools exec bun -- "$T/gate-real-run.ts" --worker=g1-m21 --case=$1 --send > "$G/gate-real-$1.out" 2>&1; r=$?; echo "$(date +%T) $1 EXIT $r"; return $r; }
run good || exit 1
i=0; until grep -q '"broken":{[^}]*"digest"' "$G/gate-real-prepared.json"; do i=$((i+1)); [ $i -gt 12 ] && { echo "broken is not uploaded, the machine is given back"; exit 4; }; sleep 5; done
run broken; exit 0
