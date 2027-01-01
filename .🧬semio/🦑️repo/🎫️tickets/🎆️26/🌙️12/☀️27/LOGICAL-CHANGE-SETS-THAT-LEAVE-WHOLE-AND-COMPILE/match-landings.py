#!/usr/bin/env python3
"""🔗 match-landings.py: for every hub re-send since the given time (output of received-sent-again-detail.py), find the landing whose rollback folder holds that path, and the gap to that landing's time. Reads the hub's rollback folders only, one level."""
import glob,json,os,re,sys,time,collections
det=open(sys.argv[1],encoding="utf8").read().splitlines()
H=os.path.expanduser("~/.local/share/semio")
L=[]
for d in glob.glob(H+"/*-rollback-2026-12-31")+glob.glob(H+"/*-rollback-2027-01-01"):
    try:j=json.load(open(d+"/rollback.json"));at=time.mktime(time.strptime(j["at"],"%Y-%m-%d %H:%M:%S"))
    except Exception:continue
    L.append((at,d,j))
L.sort()
rows=[]
for ln in det:
    m=re.match(r"(\d\d\.\d\d \d\d:\d\d:\d\d) (g1-\S+) (again|over-newer|other) set (\S+) base (\S+) first-by (\S+) ([\d.]+) s after (\S+) (.*)$",ln)
    if not m:continue
    ts,o,k,z,b,fb,gap,sh,p=m.groups()
    t=time.mktime(time.strptime("2026-"+ts,"%Y-%d.%m %H:%M:%S")) if False else None
    rows.append((ts,o,k,z,b,fb,gap,sh,p))
res=collections.Counter();out=[]
for ts,o,k,z,b,fb,gap,sh,p in rows:
    day="2026" if ts[:2]=="31" else "2027"
    t=time.mktime(time.strptime(f"{day}-{ts[3:5]}-{ts[:2]} {ts[6:]}","%Y-%m-%d %H:%M:%S"))
    hit=None
    for at,d,j in L:
        if abs(at-t)<=120 and os.path.exists(os.path.join(d,p)):
            if hit is None or abs(at-t)<abs(hit[0]-t):hit=(at,d)
    if hit:res[o,k,"in landing <=120 s"]+=1;out.append(f"{ts} {o} {k} LANDING {time.strftime('%T',time.localtime(hit[0]))} {os.path.basename(hit[1])[:60]} {p[-60:]}")
    else:
        anyp=[x for x in L if abs(x[0]-t)<=120]
        res[o,k,"no landing holds it"]+=1;out.append(f"{ts} {o} {k} NONE (landings within 120 s: {len(anyp)}) {p[-60:]}")
for k,v in sorted(res.items()):print(*k,v)
print("\n".join(out))
