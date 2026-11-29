#!/bin/zsh
# usage (cwd = checkout): run-local.sh <run> <filelist>: runs the proof test files of the list ONE AT A TIME on the coordinator (SEMIO_TEST_FILE_OFFLOAD=never) while the 1-minute load is below 45; writes G/<run>-<n>.txt and G/<run>.summary
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H219"; run=$1; i=0
: > "$G/$run.summary"
for f in $(cat "$2"); do
  i=$((i+1))
  while [ $(uptime | sed 's/.*averages: *//;s/[ ,].*//;s/\..*//') -ge 45 ]; do sleep 20; done
  SEMIO_TEST_FILE_OFFLOAD=never repo test-file "$f" > "$G/$run-$i.txt" 2>&1
  echo "$i $? $(grep -a -E '^(passed|failed) ' "$G/$run-$i.txt" | tail -1 | cut -c1-200) $f" >> "$G/$run.summary"
done
echo finished > "$G/$run.finished"
