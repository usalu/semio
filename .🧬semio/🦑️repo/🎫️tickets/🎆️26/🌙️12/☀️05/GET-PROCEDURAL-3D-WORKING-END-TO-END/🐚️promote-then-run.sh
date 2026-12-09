#!/usr/bin/env bash
# 🚦️ Retries promotion of the live tree until a sealed snapshot is promoted without refusal (up to 60 tries), restarts the graph service on it, then starts the journeys mount run ($2) and the procedural component build ($3); logs to $1.
log="$1"; T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
cd /Users/ueli/Documents/semio || exit 2
for i in $(seq 1 60); do
  out=$(SEMIO_REPO_SEAL=promote timeout 300 repo scheduler status 2>&1)
  if echo "$out" | grep -q "(promoted)\|Promoted the sealed\|^Scheduler:" && ! echo "$out" | grep -q "not promoted\|SyntaxError\|ReferenceError"; then echo "promoted on try $i $(date +%T)" >> "$log"; break; fi
  echo "try $i $(date +%T): $(echo "$out" | grep -a "not promoted\|Error" | head -1 | cut -c1-200)" >> "$log"; sleep 60
done
timeout 300 repo service host stop >/dev/null 2>&1; timeout 300 repo service host start >/dev/null 2>&1
nohup "$T/🐚️journeys-until-settled.sh" "$G/$2" mount >/dev/null 2>&1 &
sleep 60; nohup "$T/🐚️run-until-settled.sh" semio-hub-procedural-component:component "$G/$3" 8 >/dev/null 2>&1 &
echo "started $(date +%T)" >> "$log"
