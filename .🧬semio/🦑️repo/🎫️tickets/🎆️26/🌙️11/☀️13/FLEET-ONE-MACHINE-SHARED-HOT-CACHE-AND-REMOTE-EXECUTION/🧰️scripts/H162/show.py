import json,sys
f=sys.argv[1];pat=sys.argv[2] if len(sys.argv)>2 else "";n=int(sys.argv[3]) if len(sys.argv)>3 else 1800
last={}
for l in open(f):
    r=json.loads(l);last[r["file"]]=r
for k,r in last.items():
    if pat not in k:continue
    print("==",k[-90:],r["kind"],r.get("status"),r.get("pass"),r.get("fail"),r.get("origin"))
    print((r.get("tail") or r.get("detail") or "")[-n:])
