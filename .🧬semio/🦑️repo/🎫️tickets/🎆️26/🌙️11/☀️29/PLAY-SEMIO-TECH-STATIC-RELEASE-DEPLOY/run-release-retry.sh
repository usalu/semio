#!/bin/sh
# 🔁 Retries the frozen Play release while the host memory warden kills it (exit 137), waiting while free swap is under 512 MB before each attempt.
cd /Users/ueli/Documents/semio || exit 1
export SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Documents/semio/.cache
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/PLAY-SEMIO-TECH-STATIC-RELEASE-DEPLOY/🗑️generated"
n=0
while [ $n -lt 20 ]; do
  n=$((n+1))
  while :; do
    used=$(sysctl -n vm.swapusage | sed -E 's/.*used = ([0-9.]+)M.*/\1/'); total=$(sysctl -n vm.swapusage | sed -E 's/.*total = ([0-9.]+)M.*/\1/')
    fse=$(top -l 1 -pid "$(pgrep -x fseventsd)" -stats mem | tail -1 | awk '{v=$1; m=1; if (v ~ /G/) m=1024; if (v ~ /K/) m=1/1024; gsub(/[^0-9.]/,"",v); printf "%d", v*m}')
    awk -v u="$used" -v t="$total" -v f="$fse" 'BEGIN{exit !(t-u > 512 && f < 6144)}' && break
    echo "=== waiting: fseventsd ${fse} MB (needs < 6144; run: sudo killall fseventsd) $(date)"; sleep 120; continue
    echo "=== waiting for swap headroom (used ${used}M of ${total}M) $(date)"; sleep 120
  done
  echo "=== release attempt $n $(date)"
  SEMIO_OFFLOAD=never repo run @semio-tech/semio-tech-play:build --configuration=release --source=snapshot --exclude-dependencies --lang=en
  rc=$?; echo "=== release attempt $n exit $rc $(date)"
  [ $rc = 137 ] || [ $rc = 75 ] || exit $rc
done
