"""📥️ Creates files that a peer already has and this replica has not received yet; verifies sha256 and never overwrites."""
import json,subprocess,os,base64,hashlib,re,sys
env=dict(os.environ,SEMIO_LANGUAGE="en")
def call(o,verb,inp):
    p=subprocess.run(["repo","fleet","mesh","call",o,verb,"--input="+json.dumps(inp,ensure_ascii=False),"--json"],capture_output=True,text=True,env=env)
    try: return json.JSONDecoder().raw_decode(p.stdout[p.stdout.index("{"):])[0]["result"]
    except Exception: return {"rows":[],"rest":[],"fault":(p.stdout+p.stderr)[-200:]}
def tree(o,roots):
    files,todo=[],list(roots)
    while todo:
        r=call(o,"listing",{"dirs":todo[:20]}); todo=todo[20:]+r.get("rest",[])
        if r.get("fault"): print("fault",r["fault"]); break
        for row in r["rows"]:
            for n,k,*_ in row.get("entries",[]): (files if k=="f" else todo).append(row["dir"]+"/"+n)
    return files
def fetch(o,paths):
    paths=[p for p in paths if not os.path.lexists(p)]
    while paths:
        r=call(o,"read",{"paths":paths[:20]}); rest=r.get("rest",[]); done=0
        if r.get("fault"): print("fault",r["fault"]); return
        for row in r["rows"]:
            if "base64" not in row: print("refused",row.get("error"),row["path"][-90:]); continue
            b=base64.b64decode(row["base64"]); assert hashlib.sha256(b).hexdigest()==row["sha256"]
            if os.path.lexists(row["path"]): continue
            os.makedirs(os.path.dirname(row["path"]),exist_ok=True)
            with open(row["path"],"xb") as f: f.write(b)
            done+=1; print("created",len(b),row["path"][-95:])
        paths=rest+paths[20:]
        if not done and rest: return
members=re.findall(r'^\s*"([^"*]+)",?\s*$',open("Cargo.toml",encoding="utf8").read(),re.M)
missing=[m for m in members if "/" in m and not os.path.exists(m+"/Cargo.toml")]
print("missing members:",len(missing)); [print("  ",m[-110:]) for m in missing]
fetch("g1-server",tree("g1-server",sorted({m.split("/📦️packages/")[0] for m in missing if "/📦️packages/" in m})))
R="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine"
want=set()
for d,_,fs in os.walk(R):
    if "node_modules" in d: continue
    for f in fs:
        if f.endswith((".ts",".tsx")):
            for m in re.finditer(r'(?:from|import)\s*\(?\s*["\'](\.[^"\']+\.tsx?)["\']',open(os.path.join(d,f),encoding="utf8").read()):
                p=os.path.normpath(os.path.join(d,m[1]))
                if not os.path.exists(p): want.add(p)
print("missing renderer imports:",len(want)); [print("  ",p[-110:]) for p in sorted(want)]
for o in ("g1-m20","g1-server","g1-m08"): fetch(o,sorted(want))
print("still missing:",[p[-100:] for p in want if not os.path.exists(p)],[m[-80:] for m in missing if not os.path.exists(m+"/Cargo.toml")])
