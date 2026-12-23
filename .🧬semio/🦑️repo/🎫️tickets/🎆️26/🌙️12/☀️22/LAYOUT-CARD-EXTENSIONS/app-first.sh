#!/bin/sh
# Lets the Layout app build before our tests: new clone builds wait on <clone>.refresh until the app answers, its server stops, or 90 minutes pass.
# Once the running clone builds end, it deletes clone build outputs that a newer output of the same crate replaced.
set -u
FROZEN=${FROZEN:-/private/tmp/claude-501/s/133567992844/scratchpad/frozen}
: > "$FROZEN.refresh"; trap 'rm -f "$FROZEN.refresh"' EXIT
PIDS=$(pgrep -f 'LAYOUT-CARD-EXTENSIONS/(layout|stdio)-cargo\.sh'); END=$(($(date +%s) + 5400)); PRUNED=
while [ "$(date +%s)" -lt $END ]; do
  curl -s -o /dev/null --max-time 3 http://localhost:6079/ && { echo "app answers $(date +%T)"; exit 0; }
  pgrep -f 'dev playground layout react' > /dev/null || { echo "server gone $(date +%T)"; exit 1; }
  BUSY=; for pid in $PIDS; do kill -0 "$pid" 2>/dev/null && BUSY=1; done
  [ -n "$BUSY$PRUNED" ] || { PRUNED=1; python3 - "$FROZEN/.cache/b/r/m/u/l/d/b/debug/build" <<'P'
import os,shutil,sys,datetime
root=sys.argv[1];cut=datetime.datetime(2026,12,23,1,32).timestamp();n=0
def newest(d):return max((os.lstat(os.path.join(a,f)).st_mtime for a,_,fs in os.walk(d) for f in fs),default=0)
for c in os.scandir(root):
    if not c.is_dir():continue
    ages={h.path:newest(h.path) for h in os.scandir(c.path) if h.is_dir()}
    if ages and max(ages.values())>=cut:
        for h,t in ages.items():
            if t<cut:shutil.rmtree(h);n+=1
print('pruned',n)
P
    df -h / | tail -1; }
  sleep 10
done
echo "app not up after 90 minutes"; exit 2
