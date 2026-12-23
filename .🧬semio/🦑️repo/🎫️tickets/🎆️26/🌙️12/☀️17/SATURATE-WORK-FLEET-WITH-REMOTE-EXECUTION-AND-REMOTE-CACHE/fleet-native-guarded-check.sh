#!/bin/bash
log="$1"; shift
set -m
export CARGO_BUILD_JOBS=4
"$@" > "$log" 2>&1 &
pid=$!
since=0; base=0; reason=""
while kill -0 "$pid" 2>/dev/null; do
  level=$(sysctl -n kern.memorystatus_vm_pressure_level)
  swaps=$(vm_stat | awk '/Swapouts/ {print $2+0}')
  free=$(df -g / | awk 'END {print $4}')
  warden=$(repo capacity status --json --summary 2>/dev/null | sed -n 's/.*"warden":{[^}]*"level":"\([a-z]*\)".*/\1/p')
  hm=$(date +%H%M)
  if [ "$level" -ge 4 ]; then reason="pressure 4"
  elif [ "$level" -ge 2 ]; then
    if [ "$since" -eq 0 ]; then since=$(date +%s); base=$swaps
    elif [ $(($(date +%s)-since)) -gt 180 ] && [ "$swaps" -gt "$base" ]; then reason="pressure 2 over 3 minutes with rising swap-outs"; fi
  else since=0; fi
  [ "$warden" = "danger" ] && reason="guard danger"
  [ "$free" -lt 32 ] && reason="disk below 32 GiB"
  [ "$hm" -ge 0900 ] && [ "$hm" -lt 1200 ] && reason="09:00 reached"
  echo "$(date +%T) level=$level warden=$warden free=$free swapouts=$swaps" >> "$log.samples"
  if [ -n "$reason" ]; then kill -TERM -- "-$pid"; echo "STOPPED: $reason" >> "$log.samples"; break; fi
  sleep 10
done
wait "$pid"; code=$?
echo "EXIT $code $(date '+%F %T') ${reason:+STOPPED: $reason}" | tee -a "$log.samples"
