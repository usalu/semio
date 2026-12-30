"""📏 Bound a read-only allocated-block inventory without crossing mounts or custody."""
import json
import os
from pathlib import Path
import stat
import time

root = Path('.cache')
device = os.stat('.').st_dev
rows = []
for name in ('scratch','t','b'):
    base = root/name; start = time.monotonic(); deadline = start+2; count = total = skipped = errors = 0
    stack = [base]; seen = set(); complete = True
    while stack:
        if time.monotonic() > deadline or count >= 20000: complete = False; break
        path = stack.pop()
        try:
            info = path.lstat()
            if info.st_dev != device or stat.S_ISLNK(info.st_mode): skipped += 1; continue
            key = info.st_dev,info.st_ino
            if key in seen: continue
            seen.add(key); count += 1; total += info.st_blocks*512
            if stat.S_ISDIR(info.st_mode):
                with os.scandir(path) as entries:
                    for entry in entries:
                        if time.monotonic() > deadline or len(stack)+count >= 20000: complete = False; break
                        stack.append(Path(entry.path))
                if not complete: break
        except OSError: errors += 1; complete = False
    rows.append({'scope':str(base),'elapsed':round(time.monotonic()-start,3),'entries':count,'allocatedBlocksBytes':total,'skippedLinksOrDevices':skipped,'errors':errors,'complete':complete and not stack})
print(json.dumps({'device':device,'freeBytes':os.statvfs('.').f_bavail*os.statvfs('.').f_frsize,'rows':rows}))
