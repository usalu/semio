"""🔎️ Compares one source folder with peers by hash and reports, per peer, the files that differ or are absent here and which of them contain a given name; `--take <peer>` creates or replaces exactly those files as one group and keeps the old content."""
import sys,os,hashlib,base64,time,json
from concurrent.futures import ThreadPoolExecutor
T=os.path.dirname(os.path.abspath(__file__)); src=open(os.path.join(T,"fetch-missing.py"),encoding="utf8").read().split("members=re.findall")[0]; ns={}; exec(src,ns)
folder,name=sys.argv[1],sys.argv[2]; peers=[a for a in sys.argv[3:] if a.startswith("g1-")] or ["g1-server","g1-m18","g1-m20"]; take="--take" in sys.argv
sha=lambda b:hashlib.sha256(b).hexdigest()
def one(o):
    files=[f for f in ns["tree"](o,[folder]) if f.endswith((".rs",".toml",".ts",".json",".sql",".proto",".graphql"))]; rows,todo={},files
    while todo:
        r=ns["call"](o,"read",{"paths":todo[:20]})
        if r.get("fault"): return o,None,r["fault"][-160:]
        for x in r["rows"]:
            if "base64" in x: rows[x["path"]]=base64.b64decode(x["base64"])
        todo=r.get("rest",[])+todo[20:]
    return o,rows,None
with ThreadPoolExecutor(4) as pool: result=list(pool.map(one,peers))
for o,rows,fault in result:
    if rows is None: print(o,"no answer",fault); continue
    diff={p:b for p,b in rows.items() if not os.path.exists(p) or sha(open(p,"rb").read())!=sha(b)}
    here=[os.path.join(d,f) for d,_,x in os.walk(folder) for f in x]
    print(o,len(rows),"files,",len(diff),"differ, only here",len([p for p in here if p.endswith(".rs") and p not in rows]))
    for p,b in sorted(diff.items()): print("  ","NAME" if name.encode() in b else "    ","absent" if not os.path.exists(p) else time.strftime("%d %H:%M",time.localtime(os.stat(p).st_mtime)),len(b),p[len(folder):][-90:])
    if take:
        K=f"/private/tmp/claude-501/s/246139639898/scratchpad/counterpart-old/{time.strftime('%H%M%S')}"
        for p,b in diff.items():
            if os.path.exists(p): q=K+"/"+p; os.makedirs(os.path.dirname(q),exist_ok=True); open(q,"wb").write(open(p,"rb").read())
            os.makedirs(os.path.dirname(p),exist_ok=True); open(p,"wb").write(b)
        print("took",len(diff),"from",o,"old in",K); break
