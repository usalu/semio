#!/bin/sh
# 🧪️ The one run of lean-builds' installed-repo test on g1-m18 (word of the main session, 30 December about 22:14 and 31 December 00:26): waits up to 60 minutes by the published record until 1,700 MB are grantable and no incoming change waits there, in two readings, then lets this one job past the mark and the class. Start from anywhere: sh m18-installed-repo-test.sh
cd /Users/ueli/Documents/semio || exit 9
T="$(cd "$(dirname "$0")" 2>/dev/null && pwd)"; [ -f "$T/one-job-past-a-mark.py" ] || T='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE'
B=/Users/Shared/semio-store/v1/origins/g1-m18; L=/Users/ueli/.local/share/semio/rce-logs/20261231/m18-installed.log; good=0; end=$(( $(date +%s) + 3600 ))
while [ $good -lt 2 ]; do
  g=$(python3 -I -c "import json,time;w=json.load(open('$B/waiters.json'));print(w['grantableMegabytes'] if time.time()*1000-w['atMs']<120000 else 0)" 2>/dev/null || echo 0)
  q=$(python3 -I -c "import json,time;a=json.load(open('$B/attest.json'));q=a['queue'];q=q.get('incoming',9999);print((len(q) if isinstance(q,(list,dict)) else q) if time.time()*1000-a['wallMs']<120000 else 9999)" 2>/dev/null || echo 9999)
  [ "$g" -ge 1700 ] && [ "$q" -eq 0 ] && good=$((good+1)) || good=0
  [ $(date +%s) -gt $end ] && { echo "not ready within 60 minutes (grantable $g MB, $q changes waiting), nothing started"; exit 3; }
  [ $good -lt 2 ] && sleep 10
done
echo "$(date +%T) $g MB grantable, starting"
export SYNC_STARTED=$(python3 -I -c "import json;print(json.load(open('$B/activity.json'))['startedMs'])")
exec python3 -I "$T/one-job-past-a-mark.py" g1-m18 "$L" --class=test-file --disk=5 -- repo --language=en fleet run --on=g1-m18 --seconds=900 test-file "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-registry/⌨️command/🧪️tests/🏠️installed/installed-repo.test.ts"
