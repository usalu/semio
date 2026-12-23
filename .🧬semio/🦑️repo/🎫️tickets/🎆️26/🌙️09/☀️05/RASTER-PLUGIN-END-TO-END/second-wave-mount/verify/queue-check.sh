#!/usr/bin/env bash
# Usage: queue-check.sh <log-name>. Waits until no raster run waits for memory, then checks /private/tmp/r5 with the fleet.
cd /Users/ueli/Documents/semio || exit 2
waiting() {
  repo capacity status --json 2>/dev/null | python3 -c '
import json,sys,subprocess
text=sys.stdin.read()
data=json.loads(text[text.index("{"):])
data=data.get("data",data)
def raster(pid):
    while pid>1:
        row=subprocess.run(["ps","-o","ppid=,command=","-p",str(pid)],capture_output=True,text=True,errors="replace").stdout.strip()
        if not row: return False
        parent,command=row.split(None,1)
        if "check-raster-crates.sh" in command or "playground" in command: return True
        pid=int(parent)
    return False
print(sum(1 for q in data["queue"] if q.get("reason") in ("memory","queue-order") and raster(int(q["pid"]))))'
}
while :; do
  n=$(waiting)
  [ "$n" = 0 ] && break
  sleep 60
done
echo "queued at $(date '+%H:%M:%S')"
RASTER_FLEET=${RASTER_FLEET-off} RASTER_SOURCES=/private/tmp/r5 bash "$(dirname "$0")/../../check-raster-crates.sh" check "$1" ${2:-all} ${3:-}
