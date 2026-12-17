#!/usr/bin/env python3
"""↩️ Restores the fleet bytes for files report-lost-intent.py wrote with the (wrong) HEAD base; run once, then resets the state."""
import importlib.util, os, glob, json, shutil, sys
HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("r", os.path.join(HERE, "report-lost-intent.py")); r = importlib.util.module_from_spec(spec); spec.loader.exec_module(r)
st = json.load(open(r.STATE)); n = {"restored": 0, "changed-since": 0, "no-backup": 0}
for b, res in st["buckets"].items():
    for rel, v in res.items():
        if v["status"] not in ("merged", "token-merged"): continue
        bk = os.path.join(r.BACKUP, rel); cur = os.path.join(r.ROOT, rel)
        if not os.path.exists(bk): n["no-backup"] += 1; continue
        lp = os.path.join(r.LOST, b, rel); ours = open(lp, "rb").read(); theirs = open(bk, "rb").read(); base = r.nearest_base(rel, ours)[0]
        crlf = b"\r\n" in theirs and b"\r\n" not in ours + base
        work = theirs.replace(b"\r\n", b"\n") if crlf else theirs
        rc, out = r.merge(ours, base, work)
        exp = out if rc == 0 else r.token_merge(out)
        if exp is not None and crlf: exp = exp.replace(b"\n", b"\r\n")
        if exp is not None and open(cur, "rb").read() == exp:
            shutil.copyfile(bk, cur); n["restored"] += 1
        else: n["changed-since"] += 1; print("changed since:", rel[-90:])
print(n)
