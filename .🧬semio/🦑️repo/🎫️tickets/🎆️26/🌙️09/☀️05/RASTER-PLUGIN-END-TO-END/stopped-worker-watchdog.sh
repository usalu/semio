#!/bin/zsh
# 🐕️ Temporary watchdog until the warden resume fix lands: resumes repo-work processes stopped for 3+ minutes while memory is calm.
LOG="${0:h}/🗑️generated/stopped-worker-watchdog.log"
typeset -A seen
while true; do
  free=$(memory_pressure | awk -F': ' '/free percentage/{gsub("%","",$2);print $2}')
  for pid in $(ps -eo pid,state,command | awk '$2 ~ /^T/ && /semio/ {print $1}'); do
    seen[$pid]=$(( ${seen[$pid]:-0} + 1 ))
    if (( seen[$pid] >= 3 && free > 40 )); then kill -CONT $pid && echo "$(date -u +%FT%TZ) resumed $pid free=$free% $(ps -o command= -p $pid | cut -c1-160)" >> "$LOG"; seen[$pid]=0; fi
  done
  for pid in ${(k)seen}; do ps -o state= -p $pid 2>/dev/null | grep -q '^T' || unset "seen[$pid]"; done
  sleep 60
done
