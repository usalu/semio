#!/bin/sh
# 🧹️ Keeps this ticket's native build dir from filling the disk: every 10 min, when the data volume has less than 15 GB free, removes unit variants under /Users/ueli/t/cad-test-b/debug/build that are older than 3 h and superseded by a newer variant of the same crate.
# Usage: disk-guard.sh   (runs until killed; log 🗑️generated/disk-guard.log)
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
while :; do
  free=$(df -g /Users | awk 'NR==2{print $4}')
  if [ "$free" -lt 15 ]; then
    python3 - <<'PY' >> "$here/🗑️generated/disk-guard.log" 2>&1
import os,time,shutil
root='/Users/ueli/t/cad-test-b/debug/build'; now=time.time(); n=0
for c in os.listdir(root):
    d=os.path.join(root,c)
    if not os.path.isdir(d): continue
    hs=[(os.path.getmtime(os.path.join(d,h)),h) for h in os.listdir(d) if os.path.isdir(os.path.join(d,h))]
    if len(hs)<2: continue
    newest=max(hs)[0]
    for m,h in hs:
        if now-m>3*3600 and m<newest: shutil.rmtree(os.path.join(d,h),ignore_errors=True); n+=1
print(time.strftime('%T'),'pruned',n,'variants')
PY
  fi
  sleep 600
done
