#!/bin/sh
# usage: measure-selected-read.sh <label> <projects> [maxWaitSeconds]
# One selected read (repo run-many --projects=<projects> --targets=build --dry-run) at nice 10, started only while the 1-minute load is below 40.
# Arms the slice worker heap summary (control file slice-heap.json, threshold 1500 MB) for the run only, samples the largest slice worker resident size every 2 s and writes wall seconds and peak MB to <out>/<label>.txt; heap summaries land in <out>/heap.
LABEL=$1; PROJECTS=$2; WAIT=${3:-21600}
ROOT=/Users/ueli/Documents/semio
OUT=$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🗑️generated/H422
mkdir -p "$OUT/heap"
waited=0
while :; do
  load=$(uptime | sed 's/.*load averages*: *//' | awk '{gsub(",","",$1); print int($1)}')
  [ "$load" -lt 40 ] && break
  [ "$waited" -ge "$WAIT" ] && { echo "load stayed above 40 for $WAIT s, not measured" > "$OUT/$LABEL.txt"; exit 1; }
  sleep 30; waited=$((waited+30))
done
CONTROL=${TMPDIR:-/tmp}/semio-repo/$(id -u)/slice-heap.json
mkdir -p "$(dirname "$CONTROL")"
printf '{"directory":"%s","thresholdMegabytes":1500}' "$OUT/heap" > "$CONTROL"
START=$(date +%s)
cd "$ROOT" && nice -n 10 repo run-many --projects="$PROJECTS" --targets=build --dry-run > "$OUT/$LABEL.out" 2>&1 &
PID=$!
PEAK=0
while kill -0 $PID 2>/dev/null; do
  now=$(ps -axo rss=,command= | grep -i "slice" | grep -v grep | awk '{if($1>m)m=$1} END{print int(m/1024)}')
  [ "${now:-0}" -gt "$PEAK" ] && PEAK=$now
  sleep 2
done
wait $PID; EXIT=$?
END=$(date +%s)
rm -f "$CONTROL"
echo "label=$LABEL projects=$PROJECTS exit=$EXIT wallSeconds=$((END-START)) peakSliceWorkerRssMegabytes=$PEAK loadAtStart=$load" > "$OUT/$LABEL.txt"
