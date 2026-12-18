"""🐍️ Independent oracle of the edit health rules: which lane checks a path, how lane checks fold into the record of an origin, and which broken lanes defer a peer, derived with plain Python rules (no shared code) from the policy numbers and compared with the fixture."""
import json,os,sys
here=os.path.dirname(os.path.abspath(__file__))
fx=json.load(open(os.path.join(here,"🧫️fixtures","🔣️.json"),encoding="utf8"))
pol=json.load(open(os.path.join(here,"..","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["Policy"]["const"]
bad=[]
def lane_of(path):
    parts=path.split("/")
    if any(p in pol["excludedSegments"] for p in parts):return None
    name=parts[-1]
    for lane in sorted(pol["lanes"]):
        row=pol["lanes"][lane]
        if name in row["names"] or any(name.endswith(e) for e in row["extensions"]):return lane
    return None
for row in fx["routes"]:
    got=lane_of(row["path"])
    if got!=row["lane"]:bad.append(("route",row["path"],got))
stale=pol["staleMilliseconds"]
def fold(lanes,lane,outcome,agent,at):
    prev=next((l for l in lanes if l["lane"]==lane),None)
    kept=prev is not None and prev["status"]=="broken" and at-prev["atMs"]<=stale
    if outcome["status"]=="unchecked" and kept:new=dict(prev,reason=outcome.get("reason",""))
    elif outcome["status"]=="broken":
        new={"lane":lane,"status":"broken","atMs":at,"sinceMs":prev["sinceMs"] if kept else at,"agent":agent,"files":sorted(set(outcome["files"]))[:pol["maximumFiles"]],"diagnostics":outcome.get("diagnostics",[])[:pol["maximumDiagnostics"]],"reason":""}
    else:new={"lane":lane,"status":outcome["status"],"atMs":at,"sinceMs":at,"agent":agent,"files":[],"diagnostics":[],"reason":outcome.get("reason","") if outcome["status"]=="unchecked" else ""}
    return sorted([l for l in lanes if l["lane"]!=lane]+[new],key=lambda l:l["lane"])
for case in fx["folds"]:
    lanes=[];at=0
    for s in case["steps"]:
        at=s["atMs"];lanes=fold(lanes,s["lane"],s["outcome"],s["agent"],at)
    status="broken" if any(l["status"]=="broken" and at-l["atMs"]<=stale for l in lanes) else "unchecked" if any(l["status"]!="ok" for l in lanes) else "ok"
    got=[{"lane":l["lane"],"status":l["status"],"sinceMs":l["sinceMs"],"files":l["files"],"agent":l["agent"]} for l in lanes]
    if got!=case["lanes"] or status!=case.get("status",status):bad.append(("fold",case["id"],got,status))
for case in fx["deferrals"]:
    rows=[]
    for r in case["records"]:
        for l in r["lanes"]:
            if l["status"]=="broken" and case["nowMs"]-l["atMs"]<=stale:rows.append({"origin":r["origin"],"agent":l["agent"],"lane":l["lane"],"files":l["files"],"sinceMs":l["sinceMs"],"ageMs":case["nowMs"]-l["sinceMs"]})
    rows.sort(key=lambda r:(r["sinceMs"],r["origin"],r["lane"]))
    if rows!=case["rows"]:bad.append(("deferral",case["id"],rows))
import re,tempfile,shutil,glob
def toml(text):
    doc={};cur=doc
    for line in text.splitlines():
        line=line.strip()
        if not line or line.startswith("#"):continue
        m=re.match(r"^\[([A-Za-z0-9_.\-]+)\]$",line)
        if m:
            cur=doc
            for part in m.group(1).split("."):cur=cur.setdefault(part,{})
            continue
        k,v=[x.strip() for x in line.split("=",1)]
        if v.startswith("["):cur[k]=re.findall(r'"([^"]*)"',v)
        elif v.startswith("{"):cur[k]=dict(re.findall(r'([A-Za-z0-9_\-]+)\s*=\s*"([^"]*)"',v))
        else:cur[k]=v.strip('"')
    return doc
def norm(path):
    path=path.replace("\\","/")
    if path.startswith("./"):path=path[2:]
    return path.rstrip("/").lower()
def unsafe(path):
    return path=="" or path.startswith("/") or re.match(r"^[a-z]:",path) is not None or ".." in path.split("/")
def up(path):
    return path.rsplit("/",1)[0] if "/" in path else ""
def reaches(file,reach):
    f=norm(file)
    if unsafe(f):return True
    files=[norm(x) for x in reach["files"]];dirs=[norm(x) for x in reach["directories"]]
    if f in files or any(f.startswith(d+"/") for d in dirs):return True
    if reach.get("above",True) is False:return False
    above=set()
    for entry in files+dirs:
        at=up(entry)
        while True:
            above.add(at)
            if at=="":break
            at=up(at)
    return up(f) in above
def kept(scope,broken):
    out=[]
    for row in broken:
        reach=None if scope is None else scope["lanes"].get(row["lane"])
        if reach is None or len(row["files"])==0 or (len(row["files"])>=pol["maximumFiles"] and (scope or {}).get("proof")!="named-tests-widened") or any(reaches(f,reach) for f in row["files"]):out.append(row["lane"])
    return sorted(set(out))
for case in fx["relevances"]:
    got=kept(case["scope"],case["broken"])
    if got!=sorted(case["kept"]):bad.append(("relevance",case["id"],got))
import hashlib
def digest(text):return hashlib.sha256(text.encode("utf8")).hexdigest()
for case in fx["stalenesses"]:
    listed=case.get("listed",list(case["reported"]))
    bound={f:digest(c) for f,c in case["reported"].items()}
    if len(listed)==0 or len(listed)>=pol["maximumFiles"]:got=listed
    else:
        keep=[f for f in listed if unsafe(norm(f)) or bound.get(f)==(digest(case["local"][f]) if f in case["local"] else None)]
        got=keep if keep else None
    if got!=case["kept"]:bad.append(("staleness",case["id"],got))
EXT=["",".ts",".tsx",".mts",".cts",".mjs",".js",".cjs",".json"]
IDX=["🟦️.ts","🟨️.mjs","index.ts","index.js"]
IMPORTS=[re.compile(r"""\b(?:import|export)\s+(?:type\s+)?(?:[^"'`;]*?\sfrom\s*)?["']([^"'\n]+)["']"""),re.compile(r"""\bimport\s*\(\s*["']([^"'\n]+)["']\s*\)"""),re.compile(r"""\brequire\s*\(\s*["']([^"'\n]+)["']\s*\)""")]
DYNAMIC=re.compile(r"""\b(?:import|require)\s*\(\s*(?!["'`])""")
def find(root,base):
    for cand in (base,re.sub(r"\.js$",".ts",re.sub(r"\.mjs$",".mts",re.sub(r"\.cjs$",".cts",base)))):
        for e in EXT:
            if os.path.isfile(cand+e):return cand+e
    for n in IDX:
        if os.path.isfile(os.path.join(base,n)):return os.path.join(base,n)
    return None
def posix(root,path):return os.path.relpath(path,root).replace(os.sep,"/")
def test_scope(root,cwd,op):
    files=[];rest=False
    for a in op[1:]:
        if not rest and a=="--":rest=True;continue
        if not rest and a.startswith("-"):
            if a in("--json","--bail","--dry-run","--remote-only") or (a.split("=")[0] in("--tool","--workers","--language") and "=" in a):continue
            return None
        hit=None
        for base in(cwd,root):
            c=os.path.normpath(os.path.join(base,a))
            if os.path.isfile(c) and not posix(root,c).startswith(".."):hit=c;break
        if hit is None or not re.search(r"\.(ts|tsx|mts)$",hit):return None
        files.append(hit)
    if not files:return None
    used=set();dirs=set();exact=True
    for f in files:
        seen={f};queue=[f]
        while queue:
            cur=queue.pop(0);text=open(cur,encoding="utf8").read()
            if DYNAMIC.search(text):exact=False
            for rx in IMPORTS:
                for spec in rx.findall(text):
                    if not spec.startswith("."):continue
                    tgt=find(root,os.path.normpath(os.path.join(os.path.dirname(cur),spec)))
                    if tgt is None:exact=False;continue
                    if tgt not in seen:seen.add(tgt);queue.append(tgt)
        used|={posix(root,x) for x in seen}
        parts=posix(root,f).split("/")
        at=parts.index("🧪️tests") if "🧪️tests" in parts else -1
        member="/".join(parts[:at]) if at>0 else "/".join(parts[:-1])
        if member=="":return None
        dirs.add(member)
    if not exact:
        for x in used:
            ps=x.split("/");at=ps.index("🧪️tests") if "🧪️tests" in ps else -1
            m="/".join(ps[:at]) if at>0 else "/".join(ps[:-1])
            if m!="":dirs.add(m)
    key=lambda s:s.encode("utf8")
    return {"version":1,"proof":"named-tests" if exact else "named-tests-widened","lanes":{"typescript":{"files":sorted(used,key=key),"directories":sorted(dirs,key=key)},"rust":{"files":[],"directories":[],"above":False}}}
def load(root,rel):
    p=os.path.join(root,rel,"Cargo.toml") if rel!="." else os.path.join(root,"Cargo.toml")
    return toml(open(p,encoding="utf8").read()) if os.path.isfile(p) else None
def cargo_scope(root,cwd,op):
    i=1
    while i<len(op):
        a=op[i]
        if a=="--":i+=1;break
        if not a.startswith("-"):break
        f=a.split("=")[0]
        if a=="--fresh-lane":i+=1;continue
        if f in("--store","-c","--configuration","--parallelism","--tool","--workers","--language"):i+=1 if "=" in a else 2;continue
        return None
    if i<len(op) and op[i]=="update":
        tail=op[i+1:];flags=set();manifest_arg=None;package=None;j=0
        while j<len(tail):
            x=tail[j]
            if x in("--workspace","--offline"):
                if x in flags:return None
                flags.add(x);j+=1
            elif x=="--manifest-path" and manifest_arg is None:
                j+=1
                if j>=len(tail) or tail[j].startswith("-"):return None
                manifest_arg=tail[j];j+=1
            elif x in("-p","--package") and package is None:
                j+=1
                if j>=len(tail) or not re.match(r"^[A-Za-z0-9][A-Za-z0-9_-]*$",tail[j]):return None
                package=tail[j];j+=1
            else:return None
        if "--offline" not in flags or ("--workspace" in flags)==(package is not None) or manifest_arg is None:return None
        path=os.path.abspath(os.path.join(cwd,manifest_arg))
        if os.path.basename(path)!="Cargo.toml" or not os.path.isfile(path) or os.path.commonpath((root,path))!=root or path==root:return None
        return {"version":1,"proof":"cargo-workspace-lock","lanes":{"typescript":{"files":[],"directories":[]}}}
    if i>=len(op) or op[i] not in("check","test","build","clippy"):return None
    i+=1;names=[];manifest="Cargo.toml"
    while i<len(op):
        a=op[i]
        if a=="--":break
        f=a.split("=")[0]
        if a in("--lib","--bins","--tests","--examples","--benches","--all-targets","--no-run","--release","--locked","--offline","--frozen","-q","--quiet","--no-default-features"):i+=1;continue
        if f in("-p","--package","--manifest-path","--bin","--test","--example","--bench","-F","--features","--profile","--target"):
            v=a.split("=",1)[1] if "=" in a else (op[i+1] if i+1<len(op) else None)
            if not v:return None
            if f in("-p","--package"):names.append(v)
            if f=="--manifest-path":manifest=v
            i+=1 if "=" in a else 2;continue
        return None
    mdir=posix(root,os.path.dirname(os.path.normpath(os.path.join(cwd,manifest)))) or "."
    if mdir.startswith(".."):return None
    if mdir==".":mdir="."
    crates={}
    def walk(rel):
        if rel in crates:return
        doc=load(root,rel)
        if doc is None:return
        if "patch" in doc or "replace" in doc:raise ValueError("patch")
        if "package" in doc:
            crates[rel]=doc["package"]["name"]
            for sect in("dependencies","build-dependencies","dev-dependencies"):
                for dep in doc.get(sect,{}).values():
                    if isinstance(dep,dict) and "path" in dep:
                        walk(posix(root,os.path.normpath(os.path.join(root,rel,dep["path"]))) or ".")
    try:
        ws=load(root,mdir);start=[]
        base=mdir
        while True:
            doc=load(root,base)
            if doc is not None and "workspace" in doc:ws=doc;break
            if base==".":break
            base=up(base) or "."
        for pat in ws["workspace"].get("members",[]) if ws and "workspace" in ws else []:
            for m in sorted(glob.glob(os.path.join(root,base if base!="." else "",pat))):
                walk(posix(root,m))
        walk(mdir)
        if "patch" in (load(root,base) or {}) :return None
        if names:
            roots=[]
            for n in names:
                hit=[r for r,name in crates.items() if name==n]
                if not hit:return None
                roots+=hit
        else:
            if mdir not in crates:return None
            roots=[mdir]
        closure=set();stack=list(roots)
        while stack:
            r=stack.pop()
            if r in closure:continue
            closure.add(r);doc=load(root,r)
            for sect in("dependencies","build-dependencies","dev-dependencies"):
                for dep in doc.get(sect,{}).values():
                    if isinstance(dep,dict) and "path" in dep:stack.append(posix(root,os.path.normpath(os.path.join(root,r,dep["path"]))))
    except ValueError:return None
    if "." in closure:return None
    dirs=sorted(closure,key=lambda s:s.encode("utf8"))
    return {"version":1,"proof":"cargo-packages","lanes":{"typescript":{"files":[],"directories":dirs,"above":False},"rust":{"files":[],"directories":dirs}}}
for case in fx["resolutions"]:
    root=tempfile.mkdtemp(prefix="edit-health-oracle-")
    try:
        for name,text in case["files"].items():
            target=os.path.join(root,name);os.makedirs(os.path.dirname(target),exist_ok=True);open(target,"w",encoding="utf8").write(text)
        cwd=os.path.join(root,case["cwd"]);op=case["operation"]
        got=test_scope(root,cwd,op) if op[0]=="test-file" else cargo_scope(root,cwd,op) if op[0]=="cargo" else {"version":1,"proof":"typescript-only","lanes":{"rust":{"files":[],"directories":[],"above":False}}} if op[0]=="typecheck" else None
        if got!=case["scope"]:bad.append(("resolution",case["id"],got))
    finally:shutil.rmtree(root,ignore_errors=True)
for row in bad:print("MISMATCH",row)
print(len(fx["routes"]),"routes;",len(fx["folds"]),"folds;",len(fx["deferrals"]),"deferrals;",len(fx["relevances"]),"relevances;",len(fx["resolutions"]),"resolutions;",len(fx["stalenesses"]),"stalenesses;",len(bad),"mismatches")
sys.exit(1 if bad else 0)
