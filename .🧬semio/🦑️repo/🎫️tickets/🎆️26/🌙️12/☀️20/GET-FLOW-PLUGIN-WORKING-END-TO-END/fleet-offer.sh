#!/bin/sh
# 🛰️ Offers one operation to any fleet machine every three minutes until one takes it: fleet-offer.sh <log-name> <fleet run arguments>...
here=$(cd "$(dirname "$0")" && pwd -P); cd /Users/ueli/Documents/semio || exit 2
log="$here/🗑️generated/fleet/$1.log"; shift; mkdir -p "$(dirname "$log")"; tries=0
while [ $tries -lt 160 ]; do
  tries=$((tries+1)); repo fleet run --on any "$@" > "$log" 2>&1; code=$?
  grep -qE "no worker could take|no-idle-machine|declined \(refused|No compatible worker" "$log" || break
  sleep 180
done
echo "EXIT $code after $tries offers $(date '+%H:%M:%S')" >> "$log"
