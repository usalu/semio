import json,glob,time,os,collections
S="/Users/Shared/semio-store/v1/origins"
t=lambda s:time.mktime(time.strptime("2026-12-12 "+s,"%Y-%m-%d %H:%M:%S"))*1000
lo,hi=t("04:20:00"),t("04:30:00")
mine={}
for g in sorted(glob.glob(S+"/g1-m14/segments/*.jsonl"))[-3:]:
    for l in open(g,"rb"):
        try:e=json.loads(l)
        except:continue
        ms=int(e["hlc"].split("-")[0])
        if lo<=ms<=hi and not e["path"].startswith(".git/"): mine.setdefault(e["path"],[]).append(e)
print("paths",len(mine),"events",sum(len(v) for v in mine.values()))
hist=collections.defaultdict(list)
for g in glob.glob(S+"/*/segments/*.jsonl"):
    if os.stat(g).st_mtime<time.time()-4*86400: continue
    for l in open(g,"rb"):
        try:e=json.loads(l)
        except:continue
        p=e.get("path")
        if p in mine: hist[p].append(e)
res=[]
for p,evs in mine.items():
    h=sorted(hist[p],key=lambda e:e["hlc"])
    for m in evs:
        prev=[e for e in h if e["hlc"]<m["hlc"]]
        later=[e for e in h if e["hlc"]>m["hlc"]]
        pv=prev[-1] if prev else None
        same=pv and pv["operation"]==m["operation"] and pv.get("sha256")==m.get("sha256")
        res.append(dict(path=p,op=m["operation"],sha=m.get("sha256"),ms=int(m["hlc"].split("-")[0]),prevop=pv and pv["operation"],prevsha=pv and pv.get("sha256"),prevorigin=pv and pv["hlc"].split("-",2)[2],prevms=pv and int(pv["hlc"].split("-")[0]),laterevents=len(later),same=bool(same),
          hist_has_sha=any(e.get("sha256")==m.get("sha256") for e in prev)))
json.dump(res,open("full.json","w"),ensure_ascii=False)
bad=[r for r in res if not r["same"]]
print(len(res),"diff",len(bad))
for r in bad: print(time.strftime("%H:%M:%S",time.localtime(r["ms"]/1000)),r["op"],(r["sha"] or "")[:8],"prev",r["prevop"],(r["prevsha"] or "")[:8],r["prevorigin"],r["laterevents"],r["path"][-60:])
