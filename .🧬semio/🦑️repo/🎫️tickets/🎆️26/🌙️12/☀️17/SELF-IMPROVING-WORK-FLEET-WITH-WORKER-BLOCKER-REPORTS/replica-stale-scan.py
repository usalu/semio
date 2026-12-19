import sys,json,glob,collections
store=sys.argv[1] if len(sys.argv)>1 else "/Users/Shared/semio-store/v1"
by=collections.defaultdict(list)
for f in glob.glob(f"{store}/origins/*/segments/*.jsonl"):
    for l in open(f,encoding="utf8",errors="replace"):
        try:e=json.loads(l)
        except Exception:continue
        if e.get("operation")!="put" or e["path"].startswith((".git/",".cache/")):continue
        by[e["path"]].append(e)
rows=[]
for path,evs in by.items():
    seen={};evs.sort(key=lambda e:e["hlc"]);last=None
    for e in evs:
        s=e["sha256"]
        if last and s!=last["sha256"] and s in seen and e.get("base")!=None:
            kind="base-is-head" if e.get("base")==last["sha256"] else "base-other"
            rows.append((e["hlc"],e["hlc"].split("-",2)[2],kind,path,s[:8],(e.get("base") or "-")[:8],last["sha256"][:8],last["hlc"].split("-",2)[2]))
        seen[s]=e;last=e
for r in sorted(rows):print(*r,sep="\t")
