"""H191: digest of a proof run. usage: digest.py <run.jsonl> [filter-substring] [tail-chars]"""
import json,sys,re
rows={}
for l in open(sys.argv[1],encoding="utf8"):
    r=json.loads(l);rows[r["file"]]=r
flt=sys.argv[2] if len(sys.argv)>2 else "";n=int(sys.argv[3]) if len(sys.argv)>3 else 0
for f,r in rows.items():
    if flt and flt not in f:continue
    print(f[-60:],r.get("kind"),r.get("status"),r.get("pass"),r.get("fail"),r.get("origin"),r.get("seconds"))
    t=r.get("tail","")
    if n:print(t[-n:])
    else:
        for m in re.finditer(r"\(fail\)[^\n]*",t):print("   ",m.group(0)[:260])
