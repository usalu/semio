#!/bin/sh
# ⏳️ Runs the shared editor laws after the next component build exits 0: once the surface package build (build-keep.sh) has come and gone, at the latest 60 minutes after the exit. Usage (repo root): sh <this file>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
since=$(date +%H:%M:%S)
line=""
while [ -z "$line" ]; do
  line=$(grep -h '^component build exit' "$T/🗑️generated/playground"/*.log 2>/dev/null | awk -v s="$since" '{d=$(NF-1); t=$NF; gsub(/[()]/,"",d); gsub(/[()]/,"",t); if (d=="2026-12-23" && t>s) print}' | tail -1)
  [ -n "$line" ] || sleep 10
done
echo "$line"
case "$line" in "component build exit 0 "*) ;; *) exit 1 ;; esac
exited=$(date +%s)
seen=""
while [ $(($(date +%s) - exited)) -lt 3600 ]; do
  if ps -axo command | grep -v grep | grep 'build-keep.sh' | grep -q surface; then seen=1; elif [ -n "$seen" ]; then break; fi
  sleep 10
done
echo "surface build seen: ${seen:-no}; starting $(date +%T)"
SEMIO_REPO_SELF_REINSTALL=off SEMIO_FLEET_FETCH=off SEMIO_UNIT_CACHE_REMOTE=off sh "$T/🐍️audit-snapshot-law.sh" > "$T/🗑️generated/audit-snapshot.log" 2>&1
code=$?
echo "exit $code"
date
grep -n '^error\|test result\|FAILED\|panicked\|snapshot export polls\|failed test binaries\|rm restored\|Terminated' "$T/🗑️generated/audit-snapshot.log" | head -60 | cut -c1-300
