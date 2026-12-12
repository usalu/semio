import json,glob,time,os
S="/Users/Shared/semio-store/v1/origins"
lo=time.mktime(time.strptime("2026-12-12 04:20:00","%Y-%m-%d %H:%M:%S"))*1000
hi=time.mktime(time.strptime("2026-12-12 04:30:00","%Y-%m-%d %H:%M:%S"))*1000
ev=[]
for g in sorted(glob.glob(S+"/g1-m14/segments/*.jsonl"))[-3:]:
    for l in open(g,"rb"):
        try:e=json.loads(l)
        except:continue
        ms=int(e["hlc"].split("-")[0])
        if lo<=ms<=hi: e["ms"]=ms; ev.append(e)
print(len(ev))
import collections
c=collections.Counter(time.strftime("%H:%M:%S",time.localtime(e["ms"]/1000)) for e in ev if not e["path"].startswith(".git/"))
print(sorted(c.items())[-8:])
ev=[e for e in ev if not e["path"].startswith(".git/") and int(e["hlc"].split("-")[0])>=time.mktime(time.strptime("2026-12-12 04:26:00","%Y-%m-%d %H:%M:%S"))*1000]
print(len(ev))
paths={e["path"]:e for e in ev}
last={}
for g in glob.glob(S+"/*/segments/*.jsonl"):
    if "g1-m14" in g: continue
    if os.stat(g).st_mtime<time.time()-3*86400: continue
    for l in open(g,"rb"):
        try:e=json.loads(l)
        except:continue
        p=e.get("path")
        if p in paths and e["hlc"]<paths[p]["hlc"]:
            last.setdefault(p,[]).append(e)
out=[]
for p,m in paths.items():
    h=sorted(last.get(p,[]),key=lambda e:e["hlc"])
    out.append((p,m,h))
json.dump([(p,m,h[-3:]) for p,m,h in out],open("m14.json","w"),ensure_ascii=False)
for p,m,h in out:
    hh=h[-1] if h else None
    same= hh and hh["operation"]=="put" and hh.get("sha256")==m.get("sha256")
    print("SAME" if same else "DIFF", m["operation"], time.strftime("%H:%M:%S",time.localtime(m["ms"]/1000)), m.get("sha256","")[:8], "head:", (hh["hlc"].split("-")[2], hh["operation"], (hh.get("sha256") or "")[:8], time.strftime("%m-%d %H:%M",time.localtime(int(hh["hlc"].split("-")[0])/1000))) if hh else None, p[-90:])
