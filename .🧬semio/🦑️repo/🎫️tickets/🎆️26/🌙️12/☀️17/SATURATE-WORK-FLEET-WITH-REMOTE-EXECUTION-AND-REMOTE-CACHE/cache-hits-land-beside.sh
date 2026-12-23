#!/bin/sh
# 🚦️ Lands one stage beside a landing that is past its type check: waits until no type check runs, the memory guard is calm, 11 GB are available and 31 GiB of disk are free, then lands and samples the largest type check process: cache-hits-land-beside.sh <stage-directory> <log-file> [--rebase]
stage=$1 log=$2 quiet=0
shift 2
while [ "$quiet" -lt 4 ]; do
  if ! ps -axww -o command= | grep -v 'grep\|shell-snapshots' | grep -qE 'typescript/lib/tsc\.js' &&
    [ "$(df -k /private/tmp | awk 'NR==2{print int($4/1048576)}')" -ge 31 ] &&
    python3 -I -c 'import json,sys;d=json.load(open("/Users/Shared/semio-store/v1/origins/g1-server/memory.json"));h=d["host"];sys.exit(0 if d["level"]=="calm" and h["pressure"]=="normal" and h["swapOutMegabytesPerSecond"]<1 and h["availableMegabytes"]>=11264 else 1)' 2>/dev/null; then
    quiet=$((quiet + 1))
  else
    quiet=0
  fi
  sleep 15
done
echo "gates start $(date +%T)"
repo land "$stage" --language=en "$@" >"$log" 2>&1 &
land=$! peak=0
while kill -0 "$land" 2>/dev/null; do
  now=$(ps -axww -o ppid=,rss=,command= | awk '/typescript\/lib\/tsc\.js/ && !/awk/ && $2>m{m=$2} END{print int(m/1024)}')
  [ "$now" -gt "$peak" ] && peak=$now
  sleep 2
done
wait "$land"
echo "land exit $? $(date +%T), largest type check process seen on this machine $peak MB"
grep -a -E '^([a-z-]+: (passed|FAILED)|Refused|Landed|Rollback|Rust gate)|caused by this stage' "$log" | grep -av 'not caused' | cut -c1-500 | tail -20
