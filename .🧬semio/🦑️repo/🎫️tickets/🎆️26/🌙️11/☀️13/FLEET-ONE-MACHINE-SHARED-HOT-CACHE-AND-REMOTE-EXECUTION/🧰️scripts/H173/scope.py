import sys,re,collections,datetime
sys.path.insert(0,__file__.rsplit("/",1)[0])
from restarts import *
CACHE_OWN=["/🌐️remote-cache/","/🗄️cas/","/🛰️sidecar/"]
OWN={"cache":CACHE_OWN}
for r in ROLES:
    OWN.setdefault(r,["/🌐️remote-execution/"])
FM={'cache':180*60}
def ts(s):return datetime.datetime.fromisoformat(s.replace("Z","+00:00")).timestamp()
ev=events();by=collections.defaultdict(list)
for e in ev:by[e[1]].append(e)
print("foreign maximum: cache 180 min, others 60 min")
for r,rows in sorted(by.items()):
    rows.sort()
    def own(e):
        return any(any(f in norm(c) for f in OWN[r]) or re.match(r'\+\d+$',c) for c in e[4])
    for label,sel in (("all",rows),("11-28",[e for e in rows if e[0]>="2026-11-28"])):
        kept=0;pend=None
        for e in sel:
            t=ts(e[0])
            if own(e):kept+=1;pend=None;continue
            if pend is None:pend=t-e[2]
            if t-pend>=FM.get(r,60*60):kept+=1;pend=None
        print(f"{r:10s} {label:6s} restarts {len(sel):4d} -> {kept:4d}  removed {len(sel)-kept:4d} ({100*(len(sel)-kept)//max(1,len(sel))}%)")
