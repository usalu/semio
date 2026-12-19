import sys,json,glob,time
p=sys.argv[1]
ev=[]
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    for l in open(f,encoding="utf8",errors="replace"):
        if p not in l: continue
        try:e=json.loads(l)
        except: continue
        if e.get("path","").endswith(p): ev.append(e)
ev.sort(key=lambda e:e["hlc"])
for e in ev:
    t=int(e["hlc"].split("-")[0])/1000
    print(time.strftime("%m-%d %H:%M:%S",time.localtime(t)),e["hlc"].split("-",2)[2],e["operation"],(e.get("sha256") or "")[:8],"base",(e.get("base") or "-")[:8],"reassert" if e.get("reassert") else "",e.get("bytes"))
