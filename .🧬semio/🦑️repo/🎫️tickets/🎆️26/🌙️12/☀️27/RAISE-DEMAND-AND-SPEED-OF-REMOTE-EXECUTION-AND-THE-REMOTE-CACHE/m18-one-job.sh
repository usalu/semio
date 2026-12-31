#!/bin/sh
# 🎟️ ONE compile job on g1-m18 past its mark, by word of the main session (31 December, about 02:00: puzzle 2D with gltf-names-stage). Waits up to 30 minutes until 2,300 MB are grantable in two readings, starts from 15 GiB of disk, stops below 12 GiB or when memory leaves calm. Usage: sh m18-one-job.sh <log> <command with --on g1-m18…>
cd /Users/ueli/Documents/semio || exit 9
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE'; B=/Users/Shared/semio-store/v1/origins/g1-m18; L="$1"; shift; good=0; end=$(( $(date +%s) + 1800 ))
while [ $good -lt 2 ]; do
  g=$(python3 -I -c "import json,time;w=json.load(open('$B/waiters.json'));print(w['grantableMegabytes'] if time.time()*1000-w['atMs']<120000 else 0)" 2>/dev/null || echo 0)
  [ "$g" -ge 2300 ] && good=$((good+1)) || good=0
  [ $(date +%s) -gt $end ] && { echo "no room within 30 minutes ($g MB), nothing started"; exit 3; }
  [ $good -lt 2 ] && sleep 10
done
export SYNC_STARTED=$(python3 -I -c "import json;print(json.load(open('$B/activity.json'))['startedMs'])")
exec python3 -I "$T/one-job-past-a-mark.py" g1-m18 "$L" --disk=15 -- "$@"
