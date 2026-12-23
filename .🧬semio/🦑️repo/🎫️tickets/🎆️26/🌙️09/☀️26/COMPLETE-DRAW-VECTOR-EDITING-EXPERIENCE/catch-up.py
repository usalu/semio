"""🏃️ One pass that brings framework folders to the state of g1-server: takes files newer or only there unless one of our agents wrote them, sha256 verified, old content kept; lists conflicts."""
import os,sys,json,re,glob,time,hashlib,base64,subprocess,concurrent.futures as c
X="/private/tmp/claude-501/s/246139639898/scratchpad/"; K=X+"adopted-old/"; J=X+"adopted.json"; os.makedirs(K,exist_ok=True); A=json.load(open(J)) if os.path.exists(J) else {}
env=dict(os.environ,SEMIO_LANGUAGE="en"); O=os.environ.get("CATCH_UP_ORIGIN","g1-server"); N=os.environ.get("CATCH_UP_NAMES","").split(); ext=(".rs",".ts",".tsx",".json",".toml",".sql",".proto",".graphql"); sha=lambda b:hashlib.sha256(b).hexdigest()
def call(v,i):
    for _ in range(3):
        try:
            q=subprocess.run(["repo","fleet","mesh","call",O,v,"--input="+json.dumps(i,ensure_ascii=False),"--json"],capture_output=True,text=True,env=env,timeout=90); return json.JSONDecoder().raw_decode(q.stdout[q.stdout.index("{"):])[0]["result"]
        except Exception: time.sleep(1)
    return {"rows":[],"rest":[]}
def ours():
    t=[]
    for f in glob.glob("/Users/ueli/.claude/projects/-Users-ueli-Documents-semio/f1437d86-b379-4a89-9c3f-87af182f95b7/subagents/*.jsonl"):
        for l in open(f,encoding="utf8",errors="replace"):
            if '"tool_use"' in l and re.search(r'replace\(|write|sed -i|rep\(|sub\(|edit\(|"Edit"|"Write"',l): t.append(l)
    return "\n".join(t)
todo=sys.argv[1:]; cand=[]; F=os.environ.get("CATCH_UP_FLAT")
if F: todo=sorted({d for r in todo for d,ds,fs in os.walk(r) if not any(x in d for x in ("/node_modules","/target","/dist","/.")) and any(f in N for f in fs)})
with c.ThreadPoolExecutor(3) as x:
    while todo:
        parts=[todo[i:i+40] for i in range(0,len(todo),40)]; todo=[]
        for r in x.map(lambda d:call("listing",{"dirs":d}),parts):
            todo+=r.get("rest",[])
            for row in r["rows"]:
                for n,k,s,m in row.get("entries",[]):
                    p=row["dir"]+"/"+n
                    if k=="d":
                        if not F and n not in("node_modules","target","dist","🗑️generated","🤖️generated","🔌️plugin-modules","🧩️extension-modules","🗂️schema-document-index","🧭️edit-lane","📦️content"): todo.append(p)
                    elif (any(n.endswith(x) for x in N) if N else n.endswith(ext)) and (not os.path.exists(p) or os.stat(p).st_size!=s and m/1000>(A[p][1] if p in A else os.stat(p).st_mtime)): cand.append(p)
    print(len(cand),"candidates",flush=True); W=ours() if cand else ""; n=0
    for r in x.map(lambda q:call("read",{"paths":q}),[cand[i:i+15] for i in range(0,len(cand),15)]):
        for f in r["rows"]:
            if "base64" not in f: continue
            p=f["path"]; b=base64.b64decode(f["base64"]); assert sha(b)==f["sha256"]
            if os.path.exists(p):
                o=open(p,"rb").read(); own=sha(o)!=(A.get(p) or [""])[0]
                if o==b: continue
                if own:
                    q=p.split("/"); s=set(y.strip() for y in b.decode("utf8","replace").splitlines()); mine=[y for y in o.decode("utf8","replace").splitlines() if y.strip() and y.strip() not in s]
                    if ("/".join(q[-3:]) in W or len(q)>4 and q[-2] not in ("🔬️unit","🧪️tests","🧫️fixtures","🦀️rust","🟦️typescript","📥️decode") and "/".join(q[-2:]) in W) and mine and os.stat(p).st_mtime>time.mktime((2026,12,22,14,0,0,0,0,-1)): print("CONFLICT",len(mine),p); continue
                open(K+sha(p.encode())[:16]+"-"+sha(o)[:8],"wb").write(o)
            os.makedirs(os.path.dirname(p),exist_ok=True); open(p+".adopt","wb").write(b); os.replace(p+".adopt",p); A[p]=[sha(b),f["mtimeMs"]/1000]; n+=1; print("took",p[-110:])
json.dump(A,open(J,"w"),ensure_ascii=False); print(n,"taken",time.strftime("%H:%M:%S"))
