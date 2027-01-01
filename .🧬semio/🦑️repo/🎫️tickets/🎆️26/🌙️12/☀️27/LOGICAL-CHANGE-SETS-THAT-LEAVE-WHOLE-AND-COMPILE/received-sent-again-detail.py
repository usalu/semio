#!/usr/bin/env python3
"""🔁️ received-sent-again-detail.py "<YYYY-MM-DD HH:MM>": every case since the given time where an origin sends a text again that another origin sent first (same sha256, not the newest base), one line per case: second, origin, path, set size, base, seconds since the first send by the other origin; then bursts per origin and second. Reads the journals only."""
import collections,glob,json,sys,time
since=time.mktime(time.strptime(sys.argv[1],"%Y-%m-%d %H:%M"))*1000;H=collections.defaultdict(list)
for g in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in g:continue
    for l in open(g,encoding="utf8",errors="replace"):
        if '"path":".git/' in l:continue
        try:x=json.loads(l)
        except ValueError:continue
        t,n,o=x["hlc"].split("-",2);H[x["path"]].append(((int(t),int(n),o),x.get("sha256"),x.get("base"),(x.get("set") or {}).get("size")))
C=[]
for p,E in H.items():
    E.sort(key=lambda e:e[0]);first={}
    for i,(h,s,b,z) in enumerate(E):
        if s and h[0]>=since and s in first and first[s][1]!=h[2]:
            prev=E[i-1]
            kind="again" if prev[1]==s else ("over-newer" if b!=prev[1] and prev[0][2]!=h[2] else "other")
            C.append((h[0],h[2],p,z,b,(h[0]-first[s][0][0])/1000,kind,first[s][1],s[:8]))
        if s:first.setdefault(s,(h,h[2]))
f=lambda t:time.strftime("%d.%m %T",time.localtime(t/1000))
for t,o,p,z,b,d,k,fo,s in sorted(C):print(f(t),o,k,"set",z,"base",str(b)[:8],"first-by",fo,"%.1f s after"%d,s,p)
print("\nBURSTS (origin, second, count, kinds):")
Bu=collections.defaultdict(list)
for c in C:Bu[c[1],c[0]//1000].append(c)
for (o,s),v in sorted(Bu.items(),key=lambda q:q[0][1]):
    print(f(s*1000),o,len(v),dict(collections.Counter(c[6] for c in v)),"median gap %.1f s"%sorted(c[5] for c in v)[len(v)//2])
print("\nCASES",len(C),"by origin",dict(collections.Counter(c[1] for c in C)))
