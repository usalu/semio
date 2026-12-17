import json,glob,hashlib,os,subprocess,sys,tempfile,difflib,base64,re
exec(open(os.path.dirname(os.path.abspath(__file__))+"/m10-merge-plan.py").read().split("paths=sorted")[0])
apply=len(sys.argv)>1 and sys.argv[1]=="apply"
plan=json.load(open(here+"/🗑️generated/merge-plan.json"))
need={x["path"] for x in plan if not x["base"] or not x["baseBlob"]}
hist={}
if need:
    pat=re.compile(r'"path":"((?:[^"\\]|\\.)*)"')
    for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
        for line in open(f,encoding="utf-8",errors="replace"):
            if '"put"' not in line: continue
            m=pat.search(line)
            if not m: continue
            try:p=json.loads('"'+m.group(1)+'"')
            except: continue
            if p in need:
                try:e=json.loads(line)
                except: continue
                if e.get("operation")=="put": hist.setdefault(p,{})[e["sha256"]]=e["hlc"]
def text(b): return b.decode("utf-8","replace").splitlines()
def theirs_bytes(x):
    r=next((r for r in json.load(open(here+"/🗑️generated/diff-scan.json")) if r["path"]==x["path"]),None) if False else None
    return None
scan={r["path"]:r for r in json.load(open(here+"/🗑️generated/diff-scan.json"))}
out=[]
for x in plan:
    p=x["path"];cur=sha(R+p);rec=scan.get(p)
    use_disk=rec is not None and rec["cls"] in("unpublished",)
    ts=x["disk"] if use_disk else (x["theirs"])
    tb=base64.b64decode(rec["base64"]) if use_disk else (blob(ts) if ts else None)
    if tb is None: out.append((p,"no-theirs"));continue
    if cur is None: out.append((p,"server-missing"));continue
    if cur==ts: out.append((p,"same"));continue
    base=x["base"];bb=blob(base) if base else None;how="recorded"
    if bb is None:
        best=None
        for h in hist.get(p,{}):
            b=blob(h)
            if b is None: continue
            score=sum(1 for l in difflib.unified_diff(text(b),text(tb),n=0) if l[:1] in "+-")
            if best is None or score<best[0]: best=(score,h,b)
        if best is None: out.append((p,"nobase"));continue
        base,bb,how=best[1],best[2],"nearest-history"
    if cur==base: res=("ff",tb)
    elif ts==base: out.append((p,"nothing-new"));continue
    else:
        with tempfile.TemporaryDirectory() as t:
            for n,b in(("o",open(R+p,"rb").read()),("b",bb),("t",tb)): open(t+"/"+n,"wb").write(b)
            r=subprocess.run(["git","merge-file","-p","-L","server","-L","base","-L","m10",t+"/o",t+"/b",t+"/t"],capture_output=True)
            res=("merge",r.stdout) if r.returncode==0 else ("conflict",None)
    kind,data=res
    if kind=="conflict": out.append((p,"conflict:"+how));continue
    if apply:
        if sha(R+p)!=cur: out.append((p,"moved-meanwhile"));continue
        tmp=R+p+".m10-merge";open(tmp,"wb").write(data);os.replace(tmp,R+p)
    out.append((p,("written " if apply else "would ")+kind+" "+how))
for p,s in out: print(s.ljust(34),p[-95:])
