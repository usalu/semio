#!/bin/sh
# 🔔️ norm-next-end.sh <queue output>: waits for the next finished run of the queue and reports it.
T=$(cd "$(dirname "$0")" && pwd); n=$(grep -c ' end ' "$1")
while [ "$(grep -c ' end ' "$1")" -le "$n" ]; do sleep 5; done
set -- $(grep ' end ' "$1" | sed -n "$((n+1))p"); sh "$T/norm-run-report.sh" "$(ls -t "$T/🗑️generated/$3-$4-"*.txt | head -1)"; date; df -m /System/Volumes/Data | tail -1 | awk '{print $4" MB free"}'
