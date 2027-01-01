#!/usr/bin/env python3
"""🔁️ received-sent-again.py "<YYYY-MM-DD HH:MM>": how often a machine sent a text again that ANOTHER machine had sent before and that it had not written itself: unchanged while it was the newest (`again`), or over a newer one of somebody else (`OVER NEWER`). `.git` is left out. Reads the journals only."""
import bisect,collections,glob,json,re,sys,time
since=time.mktime(time.strptime(sys.argv[1],"%Y-%m-%d %H:%M"))*1000;H=collections.defaultdict(list)
for g in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in g:continue
    for l in open(g,encoding="utf8",errors="replace"):
        if '"path":".git/' in l:continue
        try:x=json.loads(l)
        except ValueError:continue
        t,n,o=x["hlc"].split("-",2);H[x["path"]].append(((int(t),int(n),o),x.get("sha256"),x.get("base"),(x.get("set") or {}).get("size")))
A=collections.Counter();O=[];last={};day=collections.Counter()
for p,E in H.items():
    E.sort(key=lambda e:e[0]);seen={}
    for i,(h,s,b,z) in enumerate(E):
        if s and h[0]>=since and s in seen and seen[s]!=h[2]:
            prev=E[i-1]
            if prev[1]==s:A[h[2],"again"]+=1;last[h[2]]=max(last.get(h[2],0),h[0]);day[h[2],time.strftime("%d.%m %H",time.localtime(h[0]/1000))]+=1
            elif b!=prev[1] and prev[0][2]!=h[2]:A[h[2],"OVER NEWER, base not the newer one"]+=1;O.append((h[0],h[2],s[:8],prev[1][:8] if prev[1] else "deletion",prev[0][2],(h[0]-prev[0][0])/1000,str(b)[:8],p))
        if s:seen.setdefault(s,h[2])
for k,v in sorted(A.items()):print(*k,v,"| last",time.strftime("%d.%m %T",time.localtime(last[k[0]]/1000)) if k[1]=="again" else "")
T=collections.defaultdict(dict)
for (o,d),v in day.items():T[o][d[3:5]+"-"+d]=v
for o in T:
    b=collections.Counter()
    for k,v in T[o].items():b[k[3:8]]+=v
    print(o,"by day:",sorted(b.items(),key=lambda q:(q[0][3:]!='12',q[0])),"| first hours:",[(k[3:],v) for k,v in sorted(T[o].items(),key=lambda q:q[0])][:3])
print("hub, by hour (since 30 Dec, 20):",[(k[1],v) for k,v in sorted(day.items(),key=lambda q:(q[0][1][3:5]!="12",q[0][1])) if k[0]=="g1-server" and (k[1]>="30.12 20" or k[1][3:5]=="01")][:34])
for t,o,s,n,w,d,b,p in sorted(O)[-25:]:print(time.strftime("%d.%m %T",time.localtime(t/1000)),o,"sent",s,"over",n,"of",w,"%.0f s later, base"%d,b,p[-70:])
