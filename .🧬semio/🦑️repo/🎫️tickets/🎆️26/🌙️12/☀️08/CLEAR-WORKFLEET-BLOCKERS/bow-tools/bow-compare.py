import json,glob,time,os,collections
S="/Users/Shared/semio-store/v1/origins"
t=lambda s:time.mktime(time.strptime("2026-12-12 "+s,"%Y-%m-%d %H:%M:%S"))*1000
lo,hi=t("05:03:30"),t("05:14:00")
mine={}
for g in sorted(glob.glob(S+"/g1-m13/segments/*.jsonl"))[-4:]:
    for l in open(g,"rb"):
        try:e=json.loads(l)
        except:continue
        ms=int(e["hlc"].split("-")[0])
        if lo<=ms<=hi and not e["path"].startswith(".git/"): mine.setdefault(e["path"],[]).append(e)
print("paths",len(mine),"events",sum(len(v) for v in mine.values()),flush=True)
hist=collections.defaultdict(list)
for g in glob.glob(S+"/*/segments/*.jsonl"):
    if os.stat(g).st_mtime<time.time()-8*86400: continue
    for l in open(g,"rb"):
        try:e=json.loads(l)
        except:continue
        p=e.get("path")
        if p in mine: hist[p].append(e)
res=[]
for p,evs in mine.items():
    h=sorted(hist[p],key=lambda e:e["hlc"])
    first=min(e["hlc"] for e in evs)
    prev=[e for e in h if e["hlc"]<first and not (e["hlc"].endswith("g1-m13") and lo<=int(e["hlc"].split("-")[0])<=hi)]
    pv=prev[-1] if prev else None
    last=sorted(evs,key=lambda e:e["hlc"])[-1]
    later=[e for e in h if e["hlc"]>last["hlc"] and not e["hlc"].endswith("g1-m13")]
    same=bool(pv and pv["operation"]==last["operation"] and pv.get("sha256")==last.get("sha256"))
    shas=set(e.get("sha256") for e in prev if e["operation"]=="put")
    kind="echo" if same else ("resurrect" if pv and pv["operation"]=="delete" and last["operation"]=="put" else ("delete-of-put" if last["operation"]=="delete" else ("historic" if last.get("sha256") in shas else ("new-path" if not pv else "genuine-new"))))
    res.append(dict(path=p,op=last["operation"],sha=last.get("sha256"),ms=int(last["hlc"].split("-")[0]),prevop=pv and pv["operation"],prevsha=pv and pv.get("sha256"),prevorigin=pv and pv["hlc"].split("-",2)[2],laterevents=len(later),kind=kind))
json.dump(res,open("bow-tools/full.json","w"),ensure_ascii=False)
print(collections.Counter(r["kind"] for r in res))
for r in res:
    if r["kind"]!="echo": print(time.strftime("%H:%M:%S",time.localtime(r["ms"]/1000)),r["kind"],r["op"],(r["sha"] or "")[:8],"prev",r["prevop"],(r["prevsha"] or "")[:8],r["prevorigin"],"later",r["laterevents"],r["path"][-70:])
