import sys,json,glob,hashlib,os
store="/Users/Shared/semio-store/v1";root=sys.argv[1]
last={}
for f in glob.glob(f"{store}/origins/*/segments/*.jsonl"):
    for l in open(f,encoding="utf8",errors="replace"):
        try:e=json.loads(l)
        except Exception:continue
        p=e.get("path","")
        if p.startswith((".git/",".cache/",".🧬semio/🦑️repo/🎫️")):continue
        if e.get("operation") not in("put","delete"):continue
        if p not in last or e["hlc"]>last[p]["hlc"]:last[p]=e
bad=[]
for p,e in last.items():
    fp=os.path.join(root,p)
    if e["operation"]=="delete":
        if os.path.exists(fp):bad.append(("local-has-deleted",p,e["hlc"]))
        continue
    if not os.path.isfile(fp):bad.append(("local-missing",p,e["hlc"]));continue
    h=hashlib.sha256(open(fp,"rb").read()).hexdigest()
    if h!=e["sha256"]:bad.append(("differs",p,e["hlc"],e["sha256"][:8],h[:8],os.stat(fp).st_mtime))
for b in sorted(bad,key=lambda x:x[2]):print(*b,sep="\t")
print("paths",len(last),"bad",len(bad),file=sys.stderr)
