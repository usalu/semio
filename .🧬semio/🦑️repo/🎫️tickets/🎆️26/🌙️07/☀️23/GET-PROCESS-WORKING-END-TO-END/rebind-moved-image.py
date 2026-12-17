#!/usr/bin/env python3
"""Re-receipts one detached image directory whose backing file was renamed into it (same inode, one name): ancestry and mount directory identity are replaced, nothing else. Usage: rebind-moved-image.py <image directory>"""
import json, os, sys
d = os.path.realpath(sys.argv[1])
r = json.load(open(os.path.join(d, "image.json")))
b = os.lstat(os.path.join(d, "fixed.dmg")); m = os.lstat(os.path.join(d, "m")); f = os.lstat(d)
assert b.st_ino == r["ino"] and b.st_size == r["size"] and b.st_nlink == 1, "backing is not the published image"
assert os.path.isdir(os.path.join(d, "m")) and m.st_dev == f.st_dev and not os.listdir(os.path.join(d, "m")), "mount point must be a detached, empty directory"
chain, p = [], os.path.dirname(d)
while True:
    chain.append(str(os.lstat(p).st_ino))
    if os.path.dirname(p) == p: break
    p = os.path.dirname(p)
r["ancestry"] = chain
r["mountDirectory"] = {"dev": str(m.st_dev), "ino": str(m.st_ino), "mode": m.st_mode}
tmp = os.path.join(d, "image.json.rebind"); open(tmp, "w").write(json.dumps(r, separators=(",", ":")) + "\n"); os.chmod(tmp, 0o600); os.rename(tmp, os.path.join(d, "image.json"))
print("rebound", d)
