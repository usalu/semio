#!/bin/sh
# 🚦️ Lands one stage once no other check or landing runs and the memory guard stayed calm for three minutes with 31 GiB of disk free: cache-hits-gated-land.sh <stage-directory> <log-file> [--rebase]
stage=$1 log=$2 quiet=0
shift 2
while [ "$quiet" -lt 12 ]; do
  if ! ps -axww -o command= | grep -v 'grep\|shell-snapshots' | grep -qE 'typescript/lib/tsc\.js|repo (land|stage typecheck)( check)? ' &&
    [ "$(df -k /private/tmp | awk 'NR==2{print int($4/1048576)}')" -ge 31 ] &&
    python3 -I -c 'import json,sys;d=json.load(open("/Users/Shared/semio-store/v1/origins/g1-server/memory.json"));h=d["host"];sys.exit(0 if d["level"]=="calm" and h["pressure"]=="normal" and h["swapOutMegabytesPerSecond"]<1 and h["availableMegabytes"]>13500 else 1)' 2>/dev/null; then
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
  now=$(ps -axww -o rss=,command= | awk '/typescript\/lib\/tsc\.js/ && !/awk/ && $1>m{m=$1} END{print int(m/1024)}')
  [ "$now" -gt "$peak" ] && peak=$now
  sleep 2
done
wait "$land"
echo "land exit $? $(date +%T), largest type check process $peak MB"
grep -a -E '^([a-z-]+: (passed|FAILED)|Refused|Landed|Rollback|Rust gate)|caused by this stage|peak' "$log" | grep -av 'not caused' | cut -c1-500 | tail -20
